//! Les réglages de la liste : le filtre (avec ses comptes) et le tri.
use gpui::{Context, IntoElement, ParentElement, Styled, div, px};
use tentacle_client::{AdminUserFilter, AdminUserSort};
use tentacle_gpui_kit::components::{Segmented, Select};
use tentacle_gpui_kit::t;

use super::UsersPage;
use crate::pan;

const SORTS: [(&str, AdminUserSort, &str); 3] = [
    ("name", AdminUserSort::Name, "admin:usersSortName"),
    ("activity", AdminUserSort::Activity, "admin:usersSortActivity"),
    ("role", AdminUserSort::Role, "admin:usersSortRole"),
];

const FILTERS: [(&str, AdminUserFilter, &str); 3] = [
    ("all", AdminUserFilter::All, "admin:filterAll"),
    ("admins", AdminUserFilter::Admins, "admin:usersFilterAdmins"),
    ("disabled", AdminUserFilter::Disabled, "admin:usersFilterDisabled"),
];

impl UsersPage {
    pub(super) fn filter_group(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let counts = self.view.get().and_then(|view| view.counts.clone());
        let page = cx.entity().downgrade();
        let mut group = Segmented::new("users-filter");
        for (key, filter, label) in FILTERS {
            let count = counts.as_ref().map(|counts| match filter {
                AdminUserFilter::All => counts.all,
                AdminUserFilter::Admins => counts.admins,
                AdminUserFilter::Disabled => counts.disabled,
            });
            group = group.option(
                key,
                count.map_or_else(|| t!(label), |count| format!("{} {count}", t!(label))),
            );
            if filter == self.filter {
                group = group.selected(key);
            }
        }
        group.on_select(move |key, _, cx| {
            let Some((_, filter, _)) = FILTERS.iter().find(|(known, ..)| *known == key) else {
                return;
            };
            let _ = page.update(cx, |page, cx| {
                page.filter = *filter;
                page.rerank(cx);
            });
        })
    }

    pub(super) fn sort_select(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let page = cx.entity().downgrade();
        let selected = SORTS
            .iter()
            .find(|(_, sort, _)| *sort == self.sort)
            .map_or("name", |(key, ..)| *key);
        let mut select = Select::new("users-sort", selected).pill();
        for (key, _, label) in SORTS {
            select = select.option(key, t!(label));
        }
        div()
            .ml_auto()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(pan::hint(t!("admin:usersSortLabel")))
            .child(select.on_select(move |key, _, cx| {
                let Some((_, sort, _)) = SORTS.iter().find(|(known, ..)| *known == key) else {
                    return;
                };
                let _ = page.update(cx, |page, cx| {
                    page.sort = *sort;
                    page.rerank(cx);
                });
            }))
    }
}
