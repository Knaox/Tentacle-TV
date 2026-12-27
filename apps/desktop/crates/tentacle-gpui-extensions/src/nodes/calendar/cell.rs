//! UNE CASE d'un mois : les affiches du jour la remplissent — une, deux, trois ou quatre —, ce qui ne tient pas se
//! compte. Son numéro se pose dessus ; aujourd'hui a son cadre vif et son numéro plein.
use gpui::{AnyElement, Context, Div, div, linear_color_stop, linear_gradient, prelude::*, px, size};
use tentacle_client::{ViewCalendarEvent, ViewTone};
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD};

use super::mosaic::{corners, tiles};
use crate::pane::Pane;
use crate::{look, media};
use tentacle_client::view_days::MonthDay;

pub(super) const RADIUS: f32 = 14.0;

/// Le filet d'état d'un jour : un point par ton présent, le plus parlant d'abord.
fn dots(events: &[&ViewCalendarEvent]) -> Option<Div> {
    let mut tones: Vec<ViewTone> = Vec::new();
    for event in events {
        if event.tone != ViewTone::Neutral && !tones.contains(&event.tone) {
            tones.push(event.tone);
        }
    }
    (!tones.is_empty()).then(|| {
        div()
            .flex()
            .gap(px(4.0))
            .children(tones.into_iter().take(3).map(|tone| {
                div()
                    .size(px(7.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(crate::nodes::card_band::media_tone(tone))
            }))
    })
}

impl Pane {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn month_cell(
        &mut self,
        key: &str,
        day: &MonthDay,
        events: &[&ViewCalendarEvent],
        today: Option<&str>,
        (width, height): (f32, f32),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let scope = format!("{key}/{}", day.date);
        let is_today = today == Some(day.date.as_str());
        let past = today.is_some_and(|today| day.date.as_str() < today);
        let open = self.ui.open_day.as_deref() == Some(day.date.as_str());
        let clip = CardClip::new(px(RADIUS));
        let pictured: Vec<&&ViewCalendarEvent> = events.iter().filter(|event| event.image.is_some()).collect();
        let places = tiles(pictured.len(), width, height);
        let mut frame = div()
            .id(look::id(&scope, "day"))
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(px(RADIUS))
            .bg(if events.is_empty() { p.fill_faint } else { p.surface_2 });
        for (index, (event, place)) in pictured.iter().zip(&places).enumerate() {
            let (x, y, w, h) = *place;
            let Some(image) = &event.image else { continue };
            frame = frame.child(
                div()
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .when(past && !open, |tile| tile.opacity(0.5))
                    .child(
                        media::image_box(look::id(&scope, &format!("p{index}")), image, size(px(w), px(h)), cx)
                            .corners(corners(*place, width, height)),
                    ),
            );
        }
        let on_image = !pictured.is_empty();
        if on_image {
            let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
            frame = frame.child(
                clip.top(px(64.0))
                    .bg(linear_gradient(180.0, stop(0.72, 0.0), stop(0.0, 1.0))),
            );
            if events.len() == 1 {
                frame = frame.child(
                    clip.bottom(px(84.0))
                        .bg(linear_gradient(180.0, stop(0.0, 0.0), stop(0.86, 1.0))),
                );
            }
        }
        let ink = match (on_image, day.inside, is_today) {
            (true, _, _) => theme::hex(0xFFFFFF),
            (_, _, true) => p.text_primary,
            (_, true, _) => p.text_secondary,
            _ => p.text_disabled,
        };
        let number = title(day.number.to_string(), TitleSize::D3).points(px(24.0)).color(ink);
        let number = if is_today {
            div()
                .h(px(30.0))
                .min_w(px(30.0))
                .px(px(8.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(theme::cta_brand_gradient())
                .child(
                    title(day.number.to_string(), TitleSize::D3)
                        .points(px(20.0))
                        .color(p.cta_brand_fg),
                )
        } else {
            div().h(px(30.0)).flex().items_center().child(number)
        };
        frame = frame.child(
            div()
                .absolute()
                .top(px(8.0))
                .left(px(10.0))
                .right(px(10.0))
                .flex()
                .items_center()
                .justify_between()
                .child(number)
                .children(dots(events)),
        );
        let hidden = events.len().saturating_sub(places.len());
        if hidden > 0 {
            frame = frame.child(
                div()
                    .absolute()
                    .right(px(8.0))
                    .bottom(px(8.0))
                    .h(px(26.0))
                    .px(px(10.0))
                    .flex()
                    .items_center()
                    .rounded(theme::RADIUS_PILL)
                    .bg(crate::nodes::card_band::PLATE)
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(theme::hex(0xFFFFFF))
                    .child(format!("+{hidden}")),
            );
        }
        if let ([only], true) = (events, on_image) {
            let facts = only
                .time
                .iter()
                .chain(only.subtitle.iter())
                .cloned()
                .collect::<Vec<_>>();
            frame = frame.child(
                div()
                    .absolute()
                    .left(px(10.0))
                    .right(px(10.0))
                    .bottom(px(9.0))
                    .flex()
                    .flex_col()
                    .text_color(theme::hex(0xFFFFFF))
                    .child(
                        div()
                            .text_size(px(13.0))
                            .line_height(px(17.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .line_clamp(2)
                            .text_ellipsis()
                            .child(only.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .line_height(px(17.0))
                            .text_color(theme::hex_alpha(0xFFFFFF, 0.78))
                            .truncate()
                            .child(facts.join(" · ")),
                    ),
            );
        }
        // Une sortie sans image se lit quand même : son nom, à la place de son affiche.
        if !on_image && !events.is_empty() {
            frame = frame.child(
                div()
                    .absolute()
                    .left(px(10.0))
                    .right(px(10.0))
                    .bottom(px(9.0))
                    .text_size(px(13.0))
                    .line_height(px(17.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .line_clamp(4)
                    .text_ellipsis()
                    .child(
                        events
                            .iter()
                            .map(|event| event.title.as_str())
                            .collect::<Vec<_>>()
                            .join(", "),
                    ),
            );
        }
        if is_today || open {
            frame = frame.child(clip.fill().border(px(2.5)).border_color(p.accent));
        }
        if !day.inside {
            frame = frame.opacity(0.42);
        }
        if events.is_empty() {
            return frame.into_any_element();
        }
        // Une seule sortie s'ouvre ; plusieurs déplient leur jour.
        let date = day.date.clone();
        let single = match events {
            [only] => only.open.clone().filter(|open| !open.disabled),
            _ => None,
        };
        frame
            .cursor_pointer()
            .hover(|style| style.opacity(1.0))
            .children(tentacle_gpui_kit::bench::probe(format!("ext.day.{}", day.date)))
            .on_click(cx.listener(move |pane, _, _, cx| match &single {
                Some(open) => pane.act(open, &scope, Default::default(), None, cx),
                None => {
                    let shown = pane.ui.open_day.as_deref() == Some(date.as_str());
                    pane.ui.open_day = (!shown).then(|| date.clone());
                    cx.notify();
                }
            }))
            .into_any_element()
    }
}
