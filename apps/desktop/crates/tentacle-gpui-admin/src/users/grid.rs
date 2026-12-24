//! La liste des comptes (`.ln` de la maquette) : le visage, le nom et le rôle, la dernière activité, les
//! appareils, « Voir en tant que » et la fiche ; les squelettes en attente, « Aucun compte », « Aucun
//! résultat », et le refus de Jellyfin (absent, injoignable) avec ses gestes.
use gpui::{
    App, Context, Div, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminUserFilter, AdminUserRow, AdminUsersView};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, IconButton, Titled as _, empty_state, skeleton,
};
use tentacle_gpui_kit::{Icon, bench, route, t, theme};

use super::UsersPage;
use crate::kit::{self, Tone};
use crate::pan;
use crate::screen::narrow;

/// Le panneau de la liste : ses lignes portent leur marge.
fn list() -> Div {
    pan::pan().py(px(6.0))
}

fn waiting() -> Div {
    list().child(pan::lines((0..8usize).map(|index| {
        div()
            .py(px(12.0))
            .flex()
            .items_center()
            .gap(px(16.0))
            .child(skeleton(
                ("user-wait-face", index),
                px(42.0),
                px(42.0),
                theme::RADIUS_PILL,
            ))
            .child(
                div()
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
            )
            .into_any_element()
    })))
}

pub fn grid(view: Option<&AdminUsersView>, window: &Window, cx: &mut Context<UsersPage>) -> Div {
    let Some(view) = view else { return waiting() };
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
    let narrow = narrow(window);
    list().child(pan::lines(
        view.rows.iter().map(|row| account(row, narrow).into_any_element()),
    ))
}

/// « Administrateur, vous » ; un compte coupé le dit d'abord.
fn role(row: &AdminUserRow) -> String {
    let user = &row.user;
    let mut said = Vec::new();
    if user.is_disabled {
        said.push(t!("admin:userDisabled"));
    }
    if user.is_administrator {
        said.push(t!("mueAdmin:users.administrator"));
    } else if !user.is_disabled {
        said.push(t!("mueAdmin:users.member"));
    }
    if row.is_self {
        said.push(t!("mueAdmin:users.you"));
    }
    said.join(", ")
}

fn devices(row: &AdminUserRow) -> String {
    match row.device_count {
        None => String::new(),
        Some(0) => t!("mueAdmin:users.noDevice"),
        Some(count) => t!("mueAdmin:users.devices", count = count),
    }
}

/// Une ligne ; elle ouvre la fiche du compte.
fn account(row: &AdminUserRow, narrow: bool) -> impl IntoElement {
    let user = &row.user;
    let activity = match (&row.activity, &user.last_activity_date) {
        (Some(time), Some(_)) => t!("admin:userActive", time = time.clone()),
        _ => t!("admin:lastActivityNever"),
    };
    let name = div()
        .min_w_0()
        .child(
            div()
                .id(SharedString::from(format!("user-name-{}", user.id)))
                .title(user.name.clone())
                .child(pan::name(user.name.clone()).truncate()),
        )
        .child(pan::hint(role(row)).truncate())
        .when(narrow, |name| name.child(pan::hint(activity.clone()).truncate()));
    // Ni soi, ni un administrateur ne se regarde de l'intérieur : la fiche dit pourquoi.
    let watched = !row.is_self && !user.is_administrator;
    let (id, said) = (user.id.clone(), user.name.clone());
    let as_them = Button::new(
        SharedString::from(format!("user-as-{}", user.id)),
        t!("mueAdmin:users.seeAs"),
    )
    .size(ButtonSize::Small)
    .variant(ButtonVariant::Ghost)
    .icon(Icon::Eye)
    .on_click(move |_, _, cx: &mut App| {
        cx.stop_propagation();
        super::sheet::confirm_impersonation(id.clone(), said.clone(), cx);
    });
    let (opened, more) = (row.clone(), row.clone());
    div()
        .id(SharedString::from(format!("user-row-{}", user.id)))
        .relative()
        .children(bench::probe(format!("admin.user.{}", user.name)))
        .py(px(12.0))
        .flex()
        .items_center()
        .gap(px(16.0))
        .cursor_pointer()
        .when(user.is_disabled, |line| line.opacity(0.6))
        .on_click(move |_, window, cx| super::sheet::open(opened.clone(), window, cx))
        .child(kit::user_avatar(&user.name, row.photo.as_deref(), 42.0))
        .child(if narrow {
            name.flex_1()
        } else {
            name.w(px(190.0)).flex_none()
        })
        .when(!narrow, |line| {
            line.child(pan::hint(activity).flex_1().min_w_0().truncate())
                .child(pan::hint(devices(row)).w(px(110.0)).flex_none().truncate())
        })
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .justify_end()
                .gap(px(4.0))
                .when(!narrow, |gestures| gestures.min_w(px(210.0)))
                .children(watched.then_some(as_them))
                .child(
                    IconButton::new(SharedString::from(format!("user-more-{}", user.id)), Icon::DotsThree)
                        .size(ButtonSize::Small)
                        .variant(ButtonVariant::Ghost)
                        .title(t!("mueAdmin:users.open", name = user.name.clone()))
                        .on_click(move |_, window, cx| {
                            cx.stop_propagation();
                            super::sheet::open(more.clone(), window, cx);
                        }),
                ),
        )
}

/// Le refus de la relève : Jellyfin absent (503), injoignable (502), autre.
pub fn error(status: u16, cx: &mut Context<UsersPage>) -> Div {
    let services = |primary: bool| {
        Button::new(
            if primary { "users-services" } else { "users-services-2" },
            t!("admin:usersOpenServices"),
        )
        .size(ButtonSize::Small)
        .variant(if primary {
            ButtonVariant::Solid
        } else {
            ButtonVariant::Soft
        })
        .on_click(|_, _, cx: &mut App| route::navigate("/admin/services", cx))
    };
    let retry = Button::new("users-retry", t!("admin:retry"))
        .size(ButtonSize::Small)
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
        .items_center()
        .child(services(true)),
        502 => kit::notice(
            Tone::Error,
            Some(t!("admin:usersUnreachable")),
            t!("admin:usersUnreachableHint"),
        )
        .items_center()
        .child(retry)
        .child(services(false)),
        _ => kit::notice(Tone::Error, Some(t!("admin:usersError")), String::new())
            .items_center()
            .child(retry),
    }
}
