//! LE JOUR OUVERT d'un mois : sous sa semaine, aux couleurs de sa première sortie, tout ce qui sort ce jour-là.
use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use tentacle_client::ViewCalendarEvent;
use tentacle_gpui_kit::components::{IconButton, TitleSize, title};
use tentacle_gpui_kit::theme::{self, Scope};
use tentacle_gpui_kit::{Icon, bench, i18n, motion, t};

use crate::look;
use crate::pane::Pane;
use tentacle_client::view_days::{parse, weekday, weekday_long};

const PAD: f32 = 22.0;
const GAP: f32 = 16.0;
const POSTER: f32 = 132.0;

/// « Vendredi 25 » ; un texte qui n'est pas une date reste tel quel. PUR.
pub(super) fn day_title(date: &str) -> String {
    match (weekday(date), parse(date)) {
        (Some(at), Some((_, _, day))) => format!("{} {day}", weekday_long(at, i18n::current_lang().code())),
        _ => date.to_owned(),
    }
}

impl Pane {
    pub(super) fn open_day(
        &mut self,
        key: &str,
        date: &str,
        events: &[&ViewCalendarEvent],
        width: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let film = events
            .iter()
            .find_map(|event| event.image.as_ref())
            .and_then(|image| self.skin_of(image, cx));
        let panel = match film {
            Some(skin) => {
                theme::scoped(Scope::Film(skin), || self.day_panel(key, date, events, width, cx)).into_any_element()
            }
            None => self.day_panel(key, date, events, width, cx).into_any_element(),
        };
        motion::rise_in(
            look::id(key, &format!("open-{date}")),
            div().w_full().child(panel),
            theme::DURATION_BASE,
            10.0,
        )
        .into_any_element()
    }

    fn day_panel(
        &mut self,
        key: &str,
        date: &str,
        events: &[&ViewCalendarEvent],
        width: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let inner = width - PAD * 2.0;
        // Autant d'affiches de front que la page en tient, à la même largeur.
        let count = ((inner + GAP) / (POSTER + GAP)).floor().max(1.0);
        let card = ((inner - GAP * (count - 1.0)) / count).floor();
        let scope = format!("{key}/open");
        let posters: Vec<AnyElement> = events
            .iter()
            .map(|event| self.event_poster(&scope, event, card, (false, false), cx))
            .collect();
        div()
            .w_full()
            .p(px(PAD))
            .flex()
            .flex_col()
            .gap(px(18.0))
            .rounded(theme::RADIUS_2XL)
            .bg(p.surface_1)
            .text_color(p.text_primary)
            .children(bench::probe("ext.day.open"))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .gap(px(14.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .items_end()
                            .gap(px(14.0))
                            .child(title(day_title(date), TitleSize::D2))
                            .child(
                                div()
                                    .pb(px(4.0))
                                    .text_size(px(15.0))
                                    .text_color(p.text_tertiary)
                                    .child(events.len().to_string()),
                            ),
                    )
                    .child(
                        div()
                            .id(look::id(&scope, "close-tip"))
                            .tooltip(tentacle_gpui_kit::components::tip(t!("extensionViews:close")))
                            .child(
                                IconButton::new(look::id(&scope, "close"), Icon::X).on_click(cx.listener(
                                    |pane, _, _, cx| {
                                        pane.ui.open_day = None;
                                        cx.notify();
                                    },
                                )),
                            ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .gap_x(px(GAP))
                    .gap_y(px(22.0))
                    .children(posters),
            )
    }
}
