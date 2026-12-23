//! L'EN-TÊTE d'une personne — `PersonHero.tsx` : le décor de son titre le mieux noté, à 60 %, sous
//! un voile qui le fond dans la page ; son portrait 2:3 ; « Filmographie · ses métiers », son nom,
//! le cœur « j'aime », le nombre de ses titres, et sa vie (naissance, décès, lieu).
use std::sync::Arc;

use gpui::{Context, Corners, Div, RenderImage, SharedString, Stateful, Window, div, prelude::*, px, size};
use tentacle_client::{CalendarDate, PersonView};
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::PersonPage;
use super::decor::decor_height;
use crate::paint::art::{self, Art, Fit};
use crate::paint::scrim::{self, scrim};
use crate::text::{Face, tracked, tracked_lines};

/// « 21 mars 1902 » / « March 21, 1902 » (`formatCalendarDate`).
fn written_date(date: CalendarDate) -> String {
    let (year, day) = (date.year as i64, date.day as i64);
    let month = i18n::tr(&format!("stats:month_{}", date.month as i64 - 1));
    match i18n::current_lang() {
        i18n::Lang::Fr => format!("{day} {month} {year}"),
        i18n::Lang::En => format!("{month} {day}, {year}"),
    }
}

/// Sa vie : naissance (et l'âge d'un vivant), décès (et l'âge atteint), lieu de naissance.
fn facts(person: &PersonView) -> Vec<(String, String)> {
    let life = &person.profile.life;
    let age = |age: f64| format!(" · {}", t!("media:personAge", count = age));
    let mut out = Vec::new();
    if let Some(born) = life.born {
        let alive = life.age.filter(|_| life.died.is_none()).map(age).unwrap_or_default();
        out.push((i18n::tr("media:personBorn"), format!("{}{alive}", written_date(born))));
    }
    if let Some(died) = life.died {
        let reached = life.age.map(age).unwrap_or_default();
        out.push((i18n::tr("media:personDied"), format!("{}{reached}", written_date(died))));
    }
    if let Some(place) = life.birth_place.clone() {
        out.push((i18n::tr("media:personBirthplace"), place));
    }
    out
}

/// Le cœur « j'aime » (`.icon-btn.btn-soft`) ; rien tant qu'on ne sait pas.
fn like_button(page: &PersonPage, name: &str, cx: &mut Context<PersonPage>) -> Option<Stateful<Div>> {
    let p = theme::palette();
    let liked = page.liked.get().copied()?.is_some();
    let label = if liked {
        t!("media:unlikeActor", name = name)
    } else {
        t!("media:likeActor", name = name)
    };
    Some(
        div()
            .id("person.like")
            .relative()
            .children(bench::probe("person.like"))
            .size(px(40.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_soft)
            .cursor_pointer()
            .hover(|style| style.bg(p.fill_strong))
            .when(page.like_pending, |button| button.opacity(0.45))
            .tooltip(tip(label))
            .child(icon(
                if liked { Icon::HeartFill } else { Icon::Heart },
                px(20.0),
                p.text_primary,
            ))
            .on_click(cx.listener(|page, _, _, cx| page.toggle_like(cx))),
    )
}

pub fn hero(
    page: &PersonPage,
    person: &PersonView,
    veil: Option<Arc<RenderImage>>,
    window: &mut Window,
    cx: &mut Context<PersonPage>,
) -> Div {
    let p = theme::palette();
    let viewport = gpui::size(tentacle_gpui_kit::page::width(window), window.viewport_size().height);
    let decor = Art::fetch(person.backdrop_url.as_deref(), window, cx);
    let decor_image = decor.image().zip(person.backdrop_url.clone()).map(|(image, url)| {
        // `object-cover opacity-60`.
        div().absolute().size_full().opacity(0.6).child(art::painted(
            image.clone(),
            url,
            Fit::Cover {
                focus_x: 0.5,
                focus_y: 0.5,
            },
            Corners::default(),
        ))
    });
    let roles: Vec<String> = person
        .facets
        .roles
        .iter()
        .filter(|entry| entry.role != "Other")
        .take(3)
        .map(|entry| i18n::tr(&format!("media:role{}", entry.role)))
        .collect();
    // `.ui-eyebrow` : 12 / 14,4, 600, capitales espacées de 0,06 em ; les métiers en secondaire.
    let eyebrow_face = |color| Face::text(12.0, 14.4, theme::WEIGHT_SEMIBOLD, 0.72, color);
    let kicker = div()
        .flex()
        .items_center()
        .child(tracked(
            &i18n::tr("media:personKicker").to_uppercase(),
            eyebrow_face(p.text_tertiary),
        ))
        .when(!roles.is_empty(), |line| {
            line.child(tracked(
                &format!("\u{a0}· {}", roles.join(" · ")).to_uppercase(),
                eyebrow_face(p.text_secondary),
            ))
        });
    let facts = facts(person);
    let text = div()
        .flex_1()
        .min_w_0()
        .pb(px(4.0))
        .child(kicker)
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    // `text-display-2` : 48, −0,03 em ; un nom long se coupe aux mots.
                    tracked_lines(
                        &person.name,
                        Face::scale(theme::DISPLAY_2, p.text_primary),
                        f32::from(viewport.width)
                            - tentacle_gpui_kit::page::SCROLLBAR_WIDTH
                            - 48.0 * 2.0
                            - 224.0
                            - 32.0
                            - 52.0,
                        3,
                    ),
                )
                .children(like_button(page, &person.name, cx)),
        )
        .child(
            div()
                .mt(px(8.0))
                .text_scale(theme::TEXT_SM)
                .text_color(p.text_secondary)
                .child(t!("media:personInLibrary", count = person.total)),
        )
        .when(!facts.is_empty(), |text| {
            // `mt-5 flex flex-wrap gap-x-8 gap-y-3`.
            text.child(
                div()
                    .mt(px(20.0))
                    .flex()
                    .flex_wrap()
                    .gap_x(px(32.0))
                    .gap_y(px(12.0))
                    .children(facts.into_iter().map(|(label, value)| {
                        div()
                            .min_w_0()
                            // `ui-eyebrow text-[11px]`.
                            .child(tracked(
                                &label.to_uppercase(),
                                Face::text(11.0, 13.2, theme::WEIGHT_SEMIBOLD, 0.66, p.text_tertiary),
                            ))
                            .child(
                                div()
                                    .mt(px(4.0))
                                    .text_scale(theme::TEXT_SM)
                                    .text_color(p.text_secondary)
                                    .child(value),
                            )
                    })),
            )
        });
    // Le portrait : `aspect-[2/3] md:w-56 rounded-tile shadow-elev-2`.
    let portrait = div()
        .flex_none()
        .w(px(224.0))
        .h(px(336.0))
        .rounded(px(16.0))
        .bg(p.surface_2)
        .shadow(theme::elev_2())
        .child(
            ImageBox::new(
                SharedString::from(format!("person-portrait-{}", person.id)),
                person.image_url.clone(),
            )
            .display_size(size(px(224.0), px(336.0)))
            .rounded(px(16.0))
            .eager(),
        );
    div()
        .relative()
        .w_full()
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .h(px(decor_height(window)))
                .overflow_hidden()
                .children(decor_image)
                .children(veil.map(|image| scrim(image, scrim::CELL, Corners::default())))
                // Le voile finit à la couleur de la page : son dernier rang l'est pour de bon (l'arrondi
                // d'une texture étirée y laissait passer un trait du décor, visible en clair).
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(1.0))
                        .bg(p.surface_0),
                ),
        )
        .child(
            // `relative flex items-end gap-8 md:px-12 md:pt-[22vh]`.
            div()
                .relative()
                .flex()
                .items_end()
                .gap(px(32.0))
                .px(px(48.0))
                .pt(px(f32::from(viewport.height) * 0.22))
                .child(portrait)
                .child(text),
        )
}
