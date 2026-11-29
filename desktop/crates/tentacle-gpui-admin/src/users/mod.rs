//! Admin › Utilisateurs (`AdminUsers.tsx`) : les tuiles chiffrées, la recherche, le filtre
//! (Tous · Admins · Désactivés, avec leurs comptes), le tri, la grille des comptes. La relève vient
//! du moteur (`admin.usersRoster`), la liste rangée aussi (`admin.usersView` : recherche, filtre,
//! tri, dates en mots) ; aucune règle ici.
mod controls;
mod grid;
pub(crate) mod sheet;

use gpui::{
    AnyView, App, AppContext, Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Subscription, Window, div, px,
};
use tentacle_client::{
    AdminAnswer, AdminIntent, AdminUserFilter, AdminUserSort, AdminUsersQuery, AdminUsersRoster, AdminUsersView,
    Client, Refused,
};
use tentacle_gpui_kit::components::{InputEvent, InputState, SearchField};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::{Icon, bench, i18n, route, t, theme};

use crate::kit::Header;
use crate::tile::{TileTone, stat_tile};

pub struct UsersPage {
    roster: Resource<AdminUsersRoster>,
    view: Resource<AdminUsersView>,
    search: Entity<InputState>,
    filter: AdminUserFilter,
    sort: AdminUserSort,
    sort_open: bool,
    /// La première mise en rang est partie (à l'arrivée de la relève).
    ranked: bool,
    _search: Subscription,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| UsersPage::new(window, cx)).into()
}

async fn roster(client: Client) -> Result<AdminUsersRoster, Refused> {
    match client.ask(AdminIntent::UsersRoster).await? {
        AdminAnswer::UsersRoster(roster) => Ok(*roster),
        _ => Err(Refused::internal()),
    }
}

async fn rank(client: Client, roster: AdminUsersRoster, query: AdminUsersQuery) -> Result<AdminUsersView, Refused> {
    match client
        .ask(AdminIntent::UsersView {
            roster: Box::new(roster),
            query,
        })
        .await?
    {
        AdminAnswer::UsersView(view) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

impl UsersPage {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(t!("admin:searchUsers")));
        let _search = cx.subscribe_in(&search, window, |page: &mut UsersPage, _, event: &InputEvent, _, cx| {
            if let InputEvent::Change = event {
                page.rerank(cx);
            }
        });
        Self {
            roster: Resource::load(cx, |page| &mut page.roster, roster),
            view: Resource::idle(),
            search,
            filter: AdminUserFilter::default(),
            sort: AdminUserSort::default(),
            sort_open: false,
            ranked: false,
            _search,
        }
    }

    /// La liste rangée d'après la relève, la recherche, le filtre et le tri.
    pub(crate) fn rerank(&mut self, cx: &mut Context<Self>) {
        let Some(read) = self.roster.get().cloned() else { return };
        self.ranked = true;
        let query = AdminUsersQuery {
            query: self.search.read(cx).value().to_string(),
            filter: self.filter,
            sort: self.sort,
            locale: i18n::current_lang().code().to_owned(),
            tz_offset_minutes: tentacle_gpui_kit::device::tz_offset_minutes(),
        };
        self.view
            .reload(cx, |page| &mut page.view, move |client| rank(client, read, query));
    }
}

impl Render for UsersPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        // La relève arrivée, la liste se range une première fois.
        if self.roster.get().is_some() && !self.ranked {
            self.rerank(cx);
        }
        let summary = self.view.get().and_then(|view| view.summary.clone());
        let loading = summary.is_none();
        let devices_failed = self.roster.get().is_some_and(|roster| roster.devices.is_none());
        let summary = summary.unwrap_or(tentacle_client::AdminUsersSummary {
            accounts: 0,
            admins: 0,
            active_week: 0,
            active_today: 0,
            devices: None,
            accounts_with_devices: 0,
        });
        let devices_hint = if devices_failed {
            Some(t!("admin:userDevicesError"))
        } else {
            summary
                .devices
                .map(|_| t!("admin:usersStatDevices", count = summary.accounts_with_devices))
        };
        let tiles = div()
            .flex()
            .gap(px(12.0))
            .child(stat_tile(
                "users-accounts",
                t!("admin:usersStatAccounts"),
                Some(summary.accounts.to_string()),
                Some(t!("admin:usersStatAdmins", count = summary.admins)),
                Icon::Users,
                TileTone::Default,
                loading,
            ))
            .child(stat_tile(
                "users-active",
                t!("admin:usersStatActive"),
                Some(summary.active_week.to_string()),
                Some(t!("admin:usersStatActiveToday", count = summary.active_today)),
                Icon::Pulse,
                TileTone::Brand,
                loading,
            ))
            .child(stat_tile(
                "users-devices",
                t!("admin:pairedDevices"),
                summary.devices.map(|count| count.to_string()),
                devices_hint,
                Icon::Devices,
                TileTone::Default,
                loading || (summary.devices.is_none() && !devices_failed),
            ));
        let header = Header::new(t!("admin:usersTitle"))
            .nav(crate::kit::users_tabs(false))
            .description(t!("admin:usersDescription"))
            .summary(tiles);
        let failed = self
            .roster
            .get()
            .and_then(|roster| roster.users.is_none().then_some(roster.error_status.unwrap_or(0)));
        let body = match failed {
            Some(status) => grid::error(status, cx).into_any_element(),
            None => div()
                .flex()
                .flex_col()
                .gap(px(24.0))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .min_w(px(224.0))
                                .max_w(px(448.0))
                                .flex_1()
                                .child(SearchField::new(&self.search)),
                        )
                        .child(self.filter_group(cx))
                        .child(self.sort_select(cx)),
                )
                .child(grid::grid(self.view.get(), cx))
                .into_any_element(),
        };
        div()
            .children(bench::probe("admin.users"))
            .child(header.render())
            .child(body)
            .child(
                div()
                    .mt(px(32.0))
                    .flex()
                    .gap(px(4.0))
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(t!("admin:usersFamilyMoved"))
                    .child(
                        div()
                            .id("users-family-link")
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.accent)
                            .cursor_pointer()
                            .hover(|style| style.underline())
                            .child(t!("admin:usersFamilyMovedLink"))
                            .on_click(|_, _, cx: &mut App| route::navigate("/admin/family", cx)),
                    ),
            )
    }
}
