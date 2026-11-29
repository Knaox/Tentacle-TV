//! Les réglages de la liste : le filtre segmenté (avec ses comptes) et le tri.
use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminUserFilter, AdminUserSort};
use tentacle_gpui_kit::{Icon, t, theme};

use super::UsersPage;

impl UsersPage {
    pub(super) fn filter_group(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let counts = self.view.get().and_then(|view| view.counts.clone());
        let options = [
            (
                AdminUserFilter::All,
                t!("admin:filterAll"),
                counts.as_ref().map(|c| c.all),
            ),
            (
                AdminUserFilter::Admins,
                t!("admin:usersFilterAdmins"),
                counts.as_ref().map(|c| c.admins),
            ),
            (
                AdminUserFilter::Disabled,
                t!("admin:usersFilterDisabled"),
                counts.as_ref().map(|c| c.disabled),
            ),
        ];
        // `ctl-segmented` : la piste `--fill-subtle`, le segment choisi en surface relevée.
        let mut group = div()
            .flex()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_subtle);
        for (index, (option, label, count)) in options.into_iter().enumerate() {
            let on = option == self.filter;
            group = group.child(
                div()
                    .id(("users-filter", index))
                    .h(px(32.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .when(on, |segment| {
                        segment
                            .bg(p.surface_3)
                            .text_color(p.text_primary)
                            .shadow(theme::elev_1())
                    })
                    .when(!on, |segment| {
                        segment
                            .text_color(p.text_secondary)
                            .hover(|style| style.text_color(theme::palette().text_primary))
                    })
                    .child(label)
                    .children(count.map(|count| div().opacity(0.8).child(count.to_string())))
                    .on_click(cx.listener(move |page, _, _, cx| {
                        page.filter = option;
                        page.rerank(cx);
                    })),
            );
        }
        group
    }

    pub(super) fn sort_select(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let all = [
            (AdminUserSort::Name, t!("admin:usersSortName")),
            (AdminUserSort::Activity, t!("admin:usersSortActivity")),
            (AdminUserSort::Role, t!("admin:usersSortRole")),
        ];
        let current = all
            .iter()
            .find(|(sort, _)| *sort == self.sort)
            .map(|(_, label)| label.clone())
            .unwrap_or_default();
        let trigger = div()
            .id("users-sort")
            // `select.field w-auto pl-3 pr-9 text-[13px] font-medium` : 142,5 de large, le chevron à droite.
            .min_w(px(142.5))
            .justify_between()
            .h(px(40.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .rounded(theme::RADIUS_MD)
            .bg(p.fill_subtle)
            .border_1()
            .border_color(p.border_subtle)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
            .text_color(p.text_primary)
            .cursor_pointer()
            .child(current)
            .child(tentacle_gpui_kit::icon(Icon::CaretDown, px(14.0), p.text_tertiary))
            .on_click(cx.listener(|page, _, _, cx| {
                page.sort_open = !page.sort_open;
                cx.notify();
            }));
        let mut list = tentacle_gpui_kit::components::menu();
        for (sort, label) in all {
            list = list.child(
                tentacle_gpui_kit::components::MenuItem::new(
                    gpui::ElementId::Name(format!("users-sort-{label}").into()),
                    label,
                )
                .checked(sort == self.sort)
                .on_click(cx.listener(move |page, _, _, cx| {
                    page.sort = sort;
                    page.sort_open = false;
                    page.rerank(cx);
                })),
            );
        }
        div()
            .ml_auto()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_tertiary)
                    .child(t!("admin:usersSortLabel")),
            )
            .child(tentacle_gpui_kit::components::dropdown(
                "users-sort-menu",
                self.sort_open,
                trigger,
                list,
                cx.listener(|page, _, _, cx| {
                    page.sort_open = false;
                    cx.notify();
                }),
            ))
    }
}
