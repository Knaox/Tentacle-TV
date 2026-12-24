//! Les parties fixes de la fiche : l'en-tête (la photo du compte), « Activité », et le pied « Voir
//! en tant que » (confirmé ; jamais pour soi ni pour un administrateur). Les appareils : `devices.rs`.
use gpui::{
    App, AppContext, Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminAnswer, AdminIntent};
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal, toast};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, engine, icon, route, t};

use super::UserSheet;
use crate::kit::{self, Tone};
use crate::sheet;

/// `SHEET_LIST` : des lignes séparées d'un filet, sur `--surface-2`, rayon de tuile.
pub(super) fn sheet_list() -> Div {
    div()
        .overflow_hidden()
        .rounded(theme::RADIUS_XL)
        .bg(theme::palette().surface_2)
}

/// `UserSheetSection` : l'intertitre discret, une pastille de portée, puis le contenu.
pub(super) fn section(title: String, scoped: bool) -> Div {
    div().child(
        div()
            .mb(px(8.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(kit::eyebrow(title))
            .when(scoped, |head| head.child(user_scope())),
    )
}

/// La pastille « Par compte » (`ScopeBadge scope="user"`).
fn user_scope() -> Div {
    let p = theme::palette();
    div()
        .h(px(24.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .gap(px(5.0))
        .rounded(theme::RADIUS_SM)
        .bg(p.fill_soft)
        .text_size(px(12.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .child(icon(Icon::UserGear, px(13.0), p.text_secondary))
        .child(t!("settingsMobile:scope.user"))
}

impl UserSheet {
    pub(super) fn header(&self, _: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let user = &self.row.user;
        let mut badges = div().mt(px(6.0)).flex().flex_wrap().gap(px(6.0));
        if user.is_administrator {
            badges = badges.child(kit::pill(Tone::Brand, t!("admin:userAdmin"), true));
        }
        if user.is_disabled {
            badges = badges.child(kit::pill(Tone::Error, t!("admin:userDisabled"), true));
        }
        if self.row.is_self {
            badges = badges.child(kit::pill_plain(Tone::Neutral, t!("admin:userYou"), true));
        }
        div()
            .flex_none()
            .flex()
            .items_start()
            .gap(px(16.0))
            .border_b_1()
            .border_color(p.border_subtle)
            .p(px(20.0))
            .child(
                kit::user_avatar(&user.name, self.row.photo.as_deref(), 64.0)
                    .when(user.is_disabled, |face| face.opacity(0.5)),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .pt(px(4.0))
                    .child(
                        div()
                            .truncate()
                            .text_scale(theme::HEADING_3)
                            .text_color(p.text_primary)
                            .child(user.name.clone()),
                    )
                    .child(badges),
            )
            .child(
                div()
                    .id("user-sheet-close")
                    .size(px(32.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::palette().fill_subtle))
                    .child(icon(Icon::X, px(16.0), p.text_secondary))
                    .on_click(|_, _, cx: &mut App| sheet::close(cx)),
            )
    }

    pub(super) fn activity(&self) -> Div {
        let p = theme::palette();
        let row = |label: String, words: Option<(String, String)>| {
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(16.0))
                .px(px(16.0))
                .py(px(12.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_secondary)
                        .child(label),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_end()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .line_height(px(20.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text_primary)
                                .child(
                                    words
                                        .as_ref()
                                        .map_or_else(|| t!("admin:userNever"), |(r, _)| capital(r)),
                                ),
                        )
                        .children(words.map(|(_, absolute)| {
                            div()
                                .text_size(px(12.0))
                                .line_height(px(16.0))
                                .text_color(p.text_tertiary)
                                .child(absolute)
                        })),
                )
        };
        let words = |date: &Option<tentacle_client::AdminDateWords>| {
            date.as_ref().map(|date| (date.relative.clone(), date.absolute.clone()))
        };
        let mut list = sheet_list().child(row(t!("admin:userLastActivity"), words(&self.row.last_activity)));
        if self.row.login_known {
            list = list.child(
                row(t!("admin:userLastLogin"), words(&self.row.last_login))
                    .border_t_1()
                    .border_color(p.border_subtle),
            );
        }
        section(t!("admin:userActivityTitle"), false).child(list)
    }

    pub(super) fn impersonation(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let user = &self.row.user;
        let footer = div()
            .flex_none()
            .border_t_1()
            .border_color(p.border_subtle)
            .bg(p.surface_sheet)
            .px(px(20.0))
            .py(px(16.0));
        if self.row.is_self || user.is_administrator {
            return footer.child(div().text_size(px(12.0)).text_color(p.text_tertiary).child(t!(
                if self.row.is_self {
                    "admin:impersonateUnavailableSelf"
                } else {
                    "admin:impersonateUnavailableAdmin"
                }
            )));
        }
        let (id, name) = (user.id.clone(), user.name.clone());
        footer.child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_size(px(12.0))
                        .line_height(px(19.5))
                        .text_color(p.text_tertiary)
                        .child(t!("admin:impersonateHint")),
                )
                .child(
                    div().flex_none().child(
                        Button::new("user-impersonate", t!("admin:impersonate"))
                            .variant(ButtonVariant::Accent)
                            .icon(Icon::Eye)
                            .on_click(
                                cx.listener(move |_, _, _, cx| confirm_impersonation(id.clone(), name.clone(), cx)),
                            ),
                    ),
                ),
        )
    }
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

/// « Voir en tant que » : la session devient celle du compte ; on revient à l'accueil.
fn confirm_impersonation(user_id: String, name: String, cx: &mut App) {
    modal::open(cx, 400.0, move |_, cx| {
        cx.new(|_| crate::confirm::Confirm {
            title: t!("admin:impersonateConfirmTitle", name = name.clone()),
            body: t!("admin:impersonateConfirm"),
            confirm: t!("admin:impersonate"),
            on_confirm: Box::new(move |cx: &mut App| {
                let client = engine::client(cx);
                let user_id = user_id.clone();
                cx.spawn(async move |cx| {
                    let answer = client.ask(AdminIntent::Impersonate { user_id }).await;
                    cx.update(|cx| match answer {
                        Ok(AdminAnswer::Impersonate(_)) => {
                            sheet::close(cx);
                            route::replace("/", cx);
                        }
                        _ => toast::failed(cx, t!("admin:impersonateError")),
                    });
                })
                .detach();
            }),
        })
        .into()
    });
}
