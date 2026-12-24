//! Le PIED de la colonne : les transferts (et l'anneau de leur file), Watch Together, les notifications
//! (et leur compte), puis le compte. Fenêtre basse : les trois sur une rangée, sans leur libellé.
use gpui::{App, Context, Div, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{connectivity, i18n, route, session, theme};

use super::Column;
use super::pill::Lit;
use super::row::{hint, row};
use crate::account_face::{Look, face};
use crate::nav_menu::NavMenu;
use crate::nav_places::{self, place};
use crate::queue_ring;

/// Ce qui se lit au bout d'une ligne du pied.
enum Tail {
    None,
    Count(usize),
    Ring(f32),
}

struct Foot {
    id: &'static str,
    glyph: Icon,
    label: SharedString,
    on: bool,
    tail: Tail,
    act: Act,
}

/// Une page part dès l'appui (`route::leads`), un panneau au clic.
enum Act {
    Go(&'static str),
    Open(fn(&mut Window, &mut App)),
}

fn feet(cx: &App) -> Vec<Foot> {
    let path = route::current(cx).path;
    let offline = connectivity::offline(cx);
    let mut feet = Vec::new();
    // Une session de PROFIL n'a rien de gardé à elle ; hors ligne, la navigation porte déjà cette page.
    if route::knows("/downloads", cx) && session::profile_session(cx).is_none() && !offline {
        let queue = bar::queue(cx);
        feet.push(Foot {
            id: "nav-downloads",
            glyph: if queue.is_some() {
                Icon::DownloadSimpleFill
            } else {
                Icon::DownloadSimple
            },
            label: i18n::tr("nav:downloads").into(),
            on: path == "/downloads",
            tail: queue.map_or(Tail::None, Tail::Ring),
            act: Act::Go("/downloads"),
        });
    }
    // Rien pour un invité de la Famille ni quand l'accès ne permet pas de rejoindre : la zone qui tient
    // le geste le dit (`bar::provide_when`). Hors ligne : ni Watch Together ni la cloche.
    if !offline && bar::available(BarAction::WatchTogether, cx) {
        feet.push(Foot {
            id: "nav-wt",
            glyph: Icon::UsersThree,
            label: i18n::tr("watchTogether:title").into(),
            on: bar::is_open(BarAction::WatchTogether, cx),
            tail: match bar::badge(BarAction::WatchTogether, cx) {
                0 => Tail::None,
                count => Tail::Count(count),
            },
            act: Act::Open(|window, cx| {
                bar::run(BarAction::WatchTogether, nav_places::of("nav-wt"), window, cx);
            }),
        });
    }
    // Seulement là où le registre du moteur rend les notifications (un serveur) : en direct, aucune (D-25).
    if !offline && tentacle_gpui_kit::cards::shared::feature_available(cx, "community.notifications") {
        let count = bar::badge(BarAction::Notifications, cx);
        feet.push(Foot {
            id: "nav-bell",
            glyph: if count > 0 { Icon::BellFill } else { Icon::Bell },
            label: i18n::tr("notifications:title").into(),
            on: bar::is_open(BarAction::Notifications, cx),
            tail: if count > 0 { Tail::Count(count) } else { Tail::None },
            act: Act::Open(|window, cx| {
                bar::run(BarAction::Notifications, nav_places::of("nav-bell"), window, cx);
            }),
        });
    }
    feet
}

/// Le compte (`.nav .n`) : le dégradé de la maison, « 9+ » au-delà de neuf.
fn count(value: usize) -> Div {
    let label = if value > 9 { "9+".to_owned() } else { value.to_string() };
    div()
        .relative()
        .flex_none()
        .h(px(18.0))
        .min_w(px(18.0))
        .px(px(5.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(theme::cta_brand_gradient())
        .text_size(px(12.0))
        .line_height(px(18.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(theme::palette().cta_brand_fg)
        .child(label)
}

/// Une part en pour cent, sans le signe.
fn percent(ratio: f32) -> String {
    format!("{:.0}", (ratio * 100.0).floor())
}

/// Une ligne du pied. `tight` : sans libellé (repliée, ou fenêtre basse), le compte en coin.
fn line(foot: Foot, tight: bool) -> Stateful<Div> {
    // Sans son libellé, la bulle le dit avec le nombre : « Téléchargements · 42 % ».
    let label = match foot.tail {
        Tail::Ring(ratio) if tight => i18n::tr_with(
            "downloads:overviewNavProgress",
            &[("label", foot.label.to_string()), ("percent", percent(ratio))],
        )
        .into(),
        _ => foot.label,
    };
    let line = row(foot.id.into(), foot.glyph, label, Lit::still(foot.on), tight);
    let line = match foot.act {
        Act::Go(address) => route::leads(line, address),
        Act::Open(act) => line.on_click(move |_, window, cx| act(window, cx)),
    };
    match foot.tail {
        Tail::None => line,
        Tail::Count(value) if tight => line.child(div().absolute().top(px(-2.0)).right(px(2.0)).child(count(value))),
        Tail::Count(value) => line.child(count(value)),
        Tail::Ring(ratio) if tight => line.child(
            div()
                .absolute()
                .top(px(2.0))
                .right(px(4.0))
                .size(px(12.0))
                .child(queue_ring::ring(ratio)),
        ),
        // Dépliée, la colonne dit le nombre : l'avancement de toute la file se lit sans ouvrir sa page.
        Tail::Ring(ratio) => line.child(
            div()
                .flex_none()
                // « Téléchargements 42 % » tient juste : l'écart de la ligne se resserre pour ce nombre.
                .ml(px(-9.0))
                .mr(px(-3.0))
                .text_size(px(12.5))
                .line_height(px(18.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(theme::palette().accent)
                .child(i18n::tr_with(
                    "mueDetail:transferPercent",
                    &[("percent", percent(ratio))],
                )),
        ),
    }
}

/// Ce que dit la ligne sous le nom : le profil ouvert, ou le rang du compte.
fn rank(cx: &App) -> Option<String> {
    if let Some(profile) = session::profile_session(cx) {
        return Some(i18n::tr(if profile.guest {
            "profilePicker:session.guestBadge"
        } else {
            "profilePicker:session.memberBadge"
        }));
    }
    let admin = session::view(cx).is_some_and(|view| view.is_admin);
    admin.then(|| i18n::tr("mue:column.administrator"))
}

pub(super) fn end(column: &Column, thin: bool, short: bool, cx: &mut Context<Column>) -> Div {
    let p = theme::palette();
    let feet = feet(cx);
    let block = if short && !thin {
        div().flex().gap(px(4.0)).children(feet.into_iter().map(|foot| {
            let on = foot.on;
            div()
                .flex_1()
                .child(line(foot, true).when(!on, |line| line.bg(p.fill_subtle)))
        }))
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(feet.into_iter().map(|foot| line(foot, thin)))
    };
    // Le nom du PROFIL ouvert sur l'appareil, sinon celui du compte.
    let name = session::profile_session(cx)
        .map(|profile| profile.name)
        .or_else(|| session::view(cx).map(|view| view.user_name))
        .unwrap_or_default();
    let open = column.open() == Some(NavMenu::Account);
    let me = div()
        .id("nav-avatar")
        .track_focus(&column.focus.avatar)
        .focus_visible(|style| style.shadow(tentacle_gpui_kit::focus::ring_shadow()))
        .relative()
        .child(place("nav-avatar"))
        .mt(px(6.0))
        .p(px(if thin { 4.0 } else { 7.0 }))
        .flex()
        .items_center()
        .gap(px(10.0))
        .when(thin, |me| me.justify_center().tooltip(hint(name.clone().into())))
        .rounded(px(14.0))
        .cursor_pointer()
        .when(open, |me| me.bg(p.fill_subtle))
        .hover(move |style| style.bg(p.fill_subtle))
        .child(
            face(&name, px(34.0), Look::of(cx))
                // Là où le portrait du profil choisi vient se ranger.
                .child(place("nav-face"))
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(14.0)),
        )
        .when(!thin, |me| {
            me.child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(15.0))
                            .line_height(px(19.0))
                            .font_weight(theme::WEIGHT_650)
                            .child(name),
                    )
                    .children(rank(cx).map(|rank| {
                        div()
                            .truncate()
                            .text_size(px(12.5))
                            .line_height(px(15.0))
                            .text_color(p.text_tertiary)
                            .child(rank)
                    })),
            )
        })
        .on_click(cx.listener(|nav, _, _, cx| nav.toggle(NavMenu::Account, cx)));
    div().flex_none().flex().flex_col().pt(px(6.0)).child(block).child(me)
}
