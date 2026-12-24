//! Les PERSONNES trouvées : une photo ronde, un nom ; le clic ouvre la page de la personne.
use gpui::{AnyElement, div, prelude::*, px, size};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{bench, route};

use super::load::PersonHit;

/// Le diamètre de la photo, et l'écart entre deux personnes.
const PHOTO: f32 = 132.0;
const GAP: f32 = 24.0;

fn tile(index: usize, person: &PersonHit) -> AnyElement {
    let p = theme::palette();
    let address = format!("/person/{}", person.id);
    let name = gpui::SharedString::from(person.name.clone());
    let photo = match &person.photo {
        // L'image REMPLIT son parent : le rond lui donne sa taille.
        Some(url) => div()
            .size(px(PHOTO))
            .child(
                ImageBox::new(("search-person-photo", index), Some(url.clone()))
                    .display_size(size(px(PHOTO), px(PHOTO)))
                    .rounded(px(PHOTO / 2.0)),
            )
            .into_any_element(),
        // Sans photo : le rond aux jetons, l'initiale du nom.
        None => div()
            .size(px(PHOTO))
            .rounded(px(PHOTO / 2.0))
            .bg(p.fill_soft)
            .flex()
            .items_center()
            .justify_center()
            .text_scale(theme::HEADING_2)
            .text_color(p.text_secondary)
            .child(person.name.chars().next().map(String::from).unwrap_or_default())
            .into_any_element(),
    };
    div()
        .id(("search-person", index))
        .w(px(PHOTO))
        .cursor_pointer()
        .hover(|style| style.opacity(0.85))
        .on_click(move |_, _, cx| {
            // Son nom se lit avant que sa page ne réponde.
            tentacle_gpui_kit::arrival::hand_over(cx, &address, name.clone());
            route::navigate(address.as_str(), cx)
        })
        .child(photo)
        .child(
            div()
                .mt(px(10.0))
                .text_scale(theme::TEXT_SM)
                .text_color(p.text_primary)
                .text_center()
                .line_clamp(2)
                .text_ellipsis()
                .child(person.name.clone()),
        )
        .into_any_element()
}

/// La bande des personnes (`PeopleStrip`), sous le titre de sa section.
pub fn strip(people: &[PersonHit]) -> AnyElement {
    div()
        .children(bench::probe("search-people"))
        .flex()
        .flex_wrap()
        .gap(px(GAP))
        .children(people.iter().enumerate().map(|(index, person)| tile(index, person)))
        .into_any_element()
}
