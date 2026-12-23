//! LE PORTRAIT d'une personne et sa biographie, repliable.
use gpui::{Context, Div, SharedString, div, prelude::*, px, size};
use tentacle_client::PersonView;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::{i18n, theme};

use super::PersonPage;
use crate::media::section;

/// Le portrait, et la biographie repliée sur ce que le moteur dit (`folded`).
pub fn portrait(page: &PersonPage, person: &PersonView, cx: &mut Context<PersonPage>) -> Option<Div> {
    let p = theme::palette();
    let profile = &person.profile;
    if profile.biography.is_empty() && person.image_url.is_none() {
        return None;
    }
    let open = page.biography_open;
    let shown = if open {
        profile.biography.len()
    } else {
        (profile.folded as usize).max(1)
    };
    let paragraphs = profile.biography.iter().take(shown).enumerate().map(|(index, text)| {
        let last = !open && profile.foldable && index + 1 == shown;
        div()
            .when(last, |paragraph| paragraph.line_clamp(5).text_ellipsis())
            .child(text.clone())
    });
    let (width, height, radius) = (200.0, 300.0, px(14.0));
    let picture = person.image_url.clone().map(|url| {
        div()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(radius)
            .bg(p.surface_2)
            .child(
                ImageBox::new(SharedString::from(format!("person-portrait-{}", person.id)), Some(url))
                    .display_size(size(px(width), px(height)))
                    .rounded(radius),
            )
    });
    let story = (!profile.biography.is_empty()).then(|| {
        div()
            .flex_1()
            .min_w_0()
            .max_w(px(680.0))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12.0))
            .text_size(px(16.0))
            .line_height(px(25.5))
            .text_color(p.text_secondary)
            .children(paragraphs)
            .when(profile.foldable, |story| {
                story.child(
                    Button::new(
                        "person.biography-toggle",
                        i18n::tr(if open { "common:showLess" } else { "common:showMore" }),
                    )
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .on_click(cx.listener(|page, _, _, cx| page.toggle_biography(cx))),
                )
            })
    });
    Some(section::section(
        i18n::tr("media:personBiography"),
        None,
        div()
            .flex()
            .items_start()
            .gap(px(28.0))
            .children(picture)
            .children(story),
    ))
}
