//! La grille des comptes (`UsersGrid.tsx`) : une carte par compte (photo, nom, pastilles, activité,
//! appareils, chevron), les squelettes en attente, « Aucun compte », « Aucun résultat », et le refus
//! de Jellyfin (absent, injoignable) avec ses gestes.
use gpui::{
    App, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminUserFilter, AdminUserRow, AdminUsersView};
use tentacle_gpui_kit::components::{Button, ButtonVariant, empty_state, panel, skeleton};
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::UsersPage;
use crate::kit::{self, Tone};

/// `grid-cols-[repeat(auto-fill,minmax(17rem,1fr))]` : trois colonnes dans la page à 1440.
const COLUMNS: u16 = 3;

pub fn grid(view: Option<&AdminUsersView>, cx: &mut Context<UsersPage>) -> Div {
    let Some(view) = view else {
        let mut grid = div().grid().grid_cols(COLUMNS).gap(px(12.0));
        for index in 0..8usize {
            grid = grid.child(
                panel()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .p(px(12.0))
                    .child(skeleton(
                        ("user-wait-face", index),
                        px(48.0),
                        px(48.0),
                        theme::RADIUS_PILL,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(skeleton(
                                ("user-wait-name", index),
                                px(96.0),
                                px(14.0),
                                theme::RADIUS_XS,
                            ))
                            .child(skeleton(
                                ("user-wait-line", index),
                                px(150.0),
                                px(12.0),
                                theme::RADIUS_XS,
                            )),
                    ),
            );
        }
        return grid;
    };
    if view.counts.as_ref().is_some_and(|counts| counts.all == 0) {
        return div().child(empty_state(t!("admin:noUsers"), String::new()));
    }
    if view.rows.is_empty() {
        return div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(12.0))
            .child(empty_state(t!("admin:usersNoMatch"), t!("admin:usersNoMatchHint")))
            .child(
                Button::new("users-show-all", t!("admin:usersShowAll"))
                    .variant(ButtonVariant::Soft)
                    .on_click(cx.listener(|page, _, window, cx| {
                        page.filter = AdminUserFilter::All;
                        page.search.update(cx, |state, cx| state.set_value("", window, cx));
                        page.rerank(cx);
                    })),
            );
    }
    view.rows
        .iter()
        .fold(div().grid().grid_cols(COLUMNS).gap(px(12.0)), |grid, row| {
            grid.child(card(row))
        })
}

fn card(row: &AdminUserRow) -> impl IntoElement {
    let p = theme::palette();
    let user = &row.user;
    let group = format!("user-card-{}", user.id);
    let activity = match (&row.activity, &user.last_activity_date) {
        (Some(time), Some(_)) => t!("admin:userActive", time = time.clone()),
        _ => t!("admin:lastActivityNever"),
    };
    let devices = row
        .device_count
        .filter(|count| *count > 0)
        .map(|count| format!(" · {}", t!("admin:userDevices", count = count)));
    let mut badges = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.0))
        .gap_y(px(4.0))
        .child(
            div()
                .truncate()
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(if user.is_disabled {
                    p.text_secondary
                } else {
                    p.text_primary
                })
                .child(user.name.clone()),
        );
    if user.is_administrator {
        badges = badges.child(kit::pill(Tone::Brand, t!("admin:userAdmin"), true));
    }
    if user.is_disabled {
        badges = badges.child(kit::pill(Tone::Error, t!("admin:userDisabled"), true));
    }
    if row.is_self {
        badges = badges.child(kit::pill_plain(Tone::Neutral, t!("admin:userYou"), true));
    }
    let opened = row.clone();
    panel()
        .id(gpui::ElementId::Name(group.clone().into()))
        .group(group.clone())
        .h_full()
        .flex()
        .items_center()
        .gap(px(12.0))
        .p(px(12.0))
        .cursor_pointer()
        .hover(|style| style.bg(theme::palette().surface_2))
        .on_click(move |_, window, cx| super::sheet::open(opened.clone(), window, cx))
        .relative()
        .children(tentacle_gpui_kit::bench::probe(format!("admin.user.{}", user.name)))
        .child(
            crate::kit::user_avatar(&user.name, row.photo.as_deref(), 48.0)
                .when(user.is_disabled, |face| face.opacity(0.8)),
        )
        .child(
            div().min_w_0().flex_1().child(badges).child(
                div()
                    .mt(px(4.0))
                    .truncate()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(activity + &devices.unwrap_or_default()),
            ),
        )
        .child(
            icon(Icon::CaretRight, px(16.0), p.text_quaternary)
                .group_hover(group, |style| style.text_color(theme::palette().text_secondary)),
        )
}

/// Le refus de la relève : Jellyfin absent (503), injoignable (502), autre.
pub fn error(status: u16, cx: &mut Context<UsersPage>) -> Div {
    let services = |primary: bool| {
        Button::new(
            if primary { "users-services" } else { "users-services-2" },
            t!("admin:usersOpenServices"),
        )
        .variant(if primary {
            ButtonVariant::Solid
        } else {
            ButtonVariant::Soft
        })
        .on_click(|_, _, cx: &mut App| route::navigate("/admin/services", cx))
    };
    let retry = Button::new("users-retry", t!("admin:retry"))
        .variant(ButtonVariant::Soft)
        .on_click(cx.listener(|page, _, _, cx| {
            page.ranked = false;
            page.roster = tentacle_gpui_kit::engine::Resource::load(cx, |page| &mut page.roster, super::roster);
            cx.notify();
        }));
    match status {
        503 => kit::notice(
            Tone::Warning,
            Some(t!("admin:usersJellyfinMissing")),
            t!("admin:usersJellyfinMissingHint"),
        )
        .child(div().mt(px(12.0)).child(services(true))),
        502 => kit::notice(
            Tone::Error,
            Some(t!("admin:usersUnreachable")),
            t!("admin:usersUnreachableHint"),
        )
        .child(
            div()
                .mt(px(12.0))
                .flex()
                .gap(px(8.0))
                .child(retry)
                .child(services(false)),
        ),
        _ => {
            kit::notice(Tone::Error, Some(t!("admin:usersError")), String::new()).child(div().mt(px(12.0)).child(retry))
        }
    }
}
