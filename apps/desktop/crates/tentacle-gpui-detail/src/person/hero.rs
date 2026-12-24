//! L'EN-TÊTE d'une personne : son nom, géant, et à droite ce qu'elle a fait, sa vie, « Aimer », « Tous ses
//! rôles » (ce que les extensions connaissent d'elle hors de la bibliothèque).
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::{CalendarDate, PersonView};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::{Icon, i18n, t, theme};

use super::PersonPage;
use crate::media::geometry::Geometry;

/// La colonne de droite, et l'écart au nom.
const ASIDE: f32 = 300.0;
const GAP: f32 = 30.0;

/// « 21 mars 1902 » / « March 21, 1902 » (`formatCalendarDate`).
fn written_date(date: CalendarDate) -> String {
    let (year, day) = (date.year as i64, date.day as i64);
    let month = i18n::tr(&format!("stats:month_{}", date.month as i64 - 1));
    match i18n::current_lang() {
        i18n::Lang::Fr => format!("{day} {month} {year}"),
        i18n::Lang::En => format!("{month} {day}, {year}"),
    }
}

/// Sa vie, une phrase par fait : naissance (l'âge d'un vivant, le lieu), décès (l'âge atteint).
fn life(person: &PersonView) -> Vec<String> {
    let life = &person.profile.life;
    let age = life.age.map(|age| t!("media:personAge", count = age));
    let line = |key: &str, parts: Vec<Option<String>>| {
        let said: Vec<String> = parts.into_iter().flatten().collect();
        (!said.is_empty()).then(|| format!("{} : {}", i18n::tr(key), said.join(", ")))
    };
    let alive = age.clone().filter(|_| life.died.is_none());
    let born = line(
        "media:personBorn",
        vec![
            life.born.map(written_date),
            life.birth_place.clone(),
            alive.filter(|_| life.born.is_some()),
        ],
    );
    let died = life
        .died
        .and_then(|died| line("media:personDied", vec![Some(written_date(died)), age]));
    born.into_iter().chain(died).collect()
}

/// « Aimer » ; rien tant qu'on ne sait pas.
fn like_button(page: &PersonPage, name: &str, cx: &mut Context<PersonPage>) -> Option<Button> {
    let liked = page.liked.get().copied()?.is_some();
    let (label, icon, hint) = if liked {
        ("mueDetail:liked", Icon::HeartFill, t!("media:unlikeActor", name = name))
    } else {
        ("mueDetail:like", Icon::Heart, t!("media:likeActor", name = name))
    };
    Some(
        Button::new("person.like", i18n::tr(label))
            .variant(if liked {
                ButtonVariant::Soft
            } else {
                ButtonVariant::Solid
            })
            .icon(icon)
            .title(hint)
            .disabled(page.like_pending)
            .on_click(cx.listener(|page, _, _, cx| page.toggle_like(cx))),
    )
}

/// À l'étroit, la colonne de droite passe sous le nom.
fn beside(geometry: &Geometry) -> bool {
    geometry.content() >= 780.0
}

/// Son nom, géant. Un nom de deux mots tient en une ligne ; plus long, il en prend deux plutôt que de fondre.
pub fn name(name: &str, geometry: &Geometry, window: &Window) -> Div {
    let room = if beside(geometry) {
        geometry.content() - ASIDE - GAP
    } else {
        geometry.content()
    };
    div().text_color(theme::palette().text_primary).child(
        title(name.to_owned(), TitleSize::D0)
            .points(px((f32::from(window.viewport_size().width) * 0.154).clamp(80.0, 280.0)))
            .max_width(px(room))
            .lines(if name.chars().count() > 22 { 2 } else { 1 }),
    )
}

pub fn hero(
    page: &PersonPage,
    person: &PersonView,
    elsewhere: bool,
    geometry: &Geometry,
    window: &Window,
    cx: &mut Context<PersonPage>,
) -> Div {
    let p = theme::palette();
    let beside = beside(geometry);
    let roles: Vec<String> = (person.facets.roles.iter())
        .filter(|entry| entry.role != "Other")
        .take(3)
        .map(|entry| i18n::tr(&format!("media:role{}", entry.role)))
        .collect();
    let mut lines = Vec::new();
    if !roles.is_empty() {
        lines.push(roles.join(", "));
    }
    lines.extend(life(person));
    if person.total > 0.0 {
        lines.push(t!("media:personInLibrary", count = person.total));
    }
    let aside = div()
        .when(beside, |aside| aside.flex_none().w(px(ASIDE)).pb(px(18.0)))
        .when(!beside, |aside| aside.mt(px(18.0)))
        .text_size(px(15.0))
        .line_height(px(22.5))
        .text_color(p.text_secondary)
        .children(lines.into_iter().map(|line| div().child(line)))
        .child(
            div()
                .mt(px(16.0))
                .flex()
                .flex_wrap()
                .gap(px(10.0))
                .children(like_button(page, &person.name, cx))
                .children(elsewhere.then(|| {
                    Button::new("person.elsewhere", i18n::tr("mueDetail:allRoles"))
                        .on_click(cx.listener(|page, _, _, cx| page.scroll_to_elsewhere(cx)))
                })),
        );
    div()
        .w_full()
        .when(beside, |hero| hero.flex().items_end().justify_between().gap(px(GAP)))
        .child(name(&person.name, geometry, window))
        .child(aside)
}
