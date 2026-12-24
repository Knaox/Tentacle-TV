//! UNE SORTIE : couchée (son affiche, son heure, son nom, son état), ou en affiche.
use gpui::{AnyElement, Context, Div, div, prelude::*, px, size};
use tentacle_client::ViewCalendarEvent;
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon};

use crate::pane::Pane;
use crate::{look, media};

/// L'heure et ce que c'est, sur une ligne.
fn facts(event: &ViewCalendarEvent) -> Option<Div> {
    let p = theme::palette();
    if event.time.is_none() && event.subtitle.is_none() {
        return None;
    }
    Some(
        div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(7.0))
            .text_size(px(13.0))
            .line_height(px(18.0))
            .children(event.time.clone().map(|time| {
                div()
                    .flex_none()
                    .font_weight(WEIGHT_BOLD)
                    .text_color(p.accent)
                    .child(time)
            }))
            .children(event.subtitle.clone().map(|what| {
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .child(what)
            })),
    )
}

impl Pane {
    /// Une sortie COUCHÉE, dans `width` ; `tall` : la hauteur de son affiche.
    pub(super) fn event_row(
        &mut self,
        key: &str,
        event: &ViewCalendarEvent,
        width: f32,
        tall: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let scope = format!("{key}/{}", event.id);
        let thumb = (tall / 1.5).round();
        let picture = match &event.image {
            Some(image) => div().child(
                media::image_box(look::id(&scope, "img"), image, size(px(thumb), px(tall)), cx)
                    .rounded(theme::RADIUS_MD),
            ),
            None => {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(Icon::FilmSlate, px(18.0), p.text_tertiary))
            }
        };
        let narrow = width < 200.0;
        let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(3.0)).child(
            div()
                .text_size(px(if narrow { 13.0 } else { 15.0 }))
                .line_height(px(if narrow { 17.0 } else { 20.0 }))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .line_clamp(2)
                .text_ellipsis()
                .child(event.title.clone()),
        );
        words = words.children(facts(event));
        if !narrow {
            words = words.children(look::badges(&event.badges).map(|row| row.mt(px(3.0))));
            words = words.children(media::logos(&scope, &event.logos, 18.0, 4, cx).map(|row| row.mt(px(3.0))));
        }
        let row = div()
            .id(look::id(&scope, "event"))
            .w(px(width))
            .p(px(if narrow { 5.0 } else { 9.0 }))
            .flex()
            .items_center()
            .gap(px(if narrow { 9.0 } else { 14.0 }))
            .rounded(theme::RADIUS_LG)
            .children(bench::probe(format!("ext.event.{}", event.id)))
            .child(
                picture
                    .flex_none()
                    .w(px(thumb))
                    .h(px(tall))
                    .rounded(theme::RADIUS_MD)
                    .bg(p.surface_2),
            )
            .child(words)
            .hover(move |style| style.bg(p.fill_soft));
        self.clickable(row, &scope, event.open.as_ref(), cx).into_any_element()
    }

    /// Une sortie en AFFICHE, large de `width` : son état dessus, son heure et son nom dessous.
    pub(super) fn event_poster(
        &mut self,
        key: &str,
        event: &ViewCalendarEvent,
        width: f32,
        (past, wide): (bool, bool),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let scope = format!("{key}/{}", event.id);
        // `wide` : son image de fond en 16:9, si l'extension la donne ; sinon son affiche.
        let backdrop = event.backdrop.as_ref().filter(|_| wide);
        let height = (width * if backdrop.is_some() { 9.0 / 16.0 } else { 1.5 }).round();
        let clip = CardClip::new(theme::RADIUS_LG);
        let picture = backdrop.or(event.image.as_ref()).map(|image| {
            clip.image(media::image_box(
                look::id(&scope, "img"),
                image,
                size(px(width), px(height)),
                cx,
            ))
        });
        let frame = div()
            .relative()
            .w(px(width))
            .h(px(height))
            .rounded(clip.radius())
            .bg(p.surface_2)
            .when(past, |frame| frame.opacity(0.6))
            .children(picture)
            .child(
                div()
                    .absolute()
                    .left(px(8.0))
                    .bottom(px(8.0))
                    .right(px(8.0))
                    .flex()
                    .flex_wrap()
                    .gap(px(5.0))
                    .children(event.badges.iter().take(1).map(look::badge_on_media)),
            );
        let card = div()
            .id(look::id(&scope, "event"))
            .relative()
            .flex_none()
            .w(px(width))
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(bench::probe(format!("ext.event.{}", event.id)))
            .child(frame)
            .child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(19.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(event.title.clone()),
            )
            .children(facts(event))
            .children(media::logos(&scope, &event.logos, 18.0, 4, cx).map(|row| row.mt(px(4.0))));
        self.clickable(card, &scope, event.open.as_ref(), cx).into_any_element()
    }
}
