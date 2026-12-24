//! Admin › Utilisateurs : les comptes en une phrase, la recherche, le filtre (Tous · Admins ·
//! Désactivés, avec leurs nombres), le tri, la liste. La relève vient
//! du moteur (`admin.usersRoster`), la liste rangée aussi (`admin.usersView` : recherche, filtre,
//! tri, dates en mots) ; aucune règle ici.
mod controls;
mod grid;
pub(crate) mod sheet;

use gpui::{
    AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div,
    px,
};
use tentacle_client::{
    AdminAnswer, AdminIntent, AdminUserFilter, AdminUserSort, AdminUsersQuery, AdminUsersRoster, AdminUsersSummary,
    AdminUsersView, Client, Refused,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputEvent, InputState, SearchField};
use tentacle_gpui_kit::engine::{QueryKey, Resource};
use tentacle_gpui_kit::{Icon, bench, i18n, route, t};

use crate::kit::Header;
use crate::pan;

pub struct UsersPage {
    roster: Resource<AdminUsersRoster>,
    view: Resource<AdminUsersView>,
    search: Entity<InputState>,
    filter: AdminUserFilter,
    sort: AdminUserSort,
    /// La relève déjà rangée : une autre, relue derrière, se range à son tour.
    ranked: Option<String>,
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

/// De quoi reconnaître une relève.
fn stamp(roster: &AdminUsersRoster) -> String {
    serde_json::to_string(roster).unwrap_or_default()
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
            roster: Resource::remembered(cx, QueryKey::new("admin.roster", &()), |page| &mut page.roster, roster),
            view: Resource::idle(),
            search,
            filter: AdminUserFilter::default(),
            sort: AdminUserSort::default(),
            ranked: None,
            _search,
        }
    }

    /// La liste rangée d'après la relève, la recherche, le filtre et le tri.
    pub(crate) fn rerank(&mut self, cx: &mut Context<Self>) {
        let Some(read) = self.roster.get().cloned() else { return };
        self.ranked = Some(stamp(&read));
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

/// « 10 comptes, dont 2 administrateurs. 6 actifs cette semaine… 17 appareils jumelés. »
fn sentence(summary: Option<&AdminUsersSummary>, devices_failed: bool) -> String {
    let Some(summary) = summary else {
        return t!("admin:usersDescription");
    };
    let devices = match summary.devices {
        _ if devices_failed => Some(t!("admin:userDevicesError")),
        Some(count) => Some(t!("mueAdmin:users.paired", count = count)),
        None => None,
    };
    [
        Some(t!("mueAdmin:users.accounts", count = summary.accounts)),
        Some(t!("mueAdmin:users.admins", count = summary.admins)),
        Some(t!("mueAdmin:users.activeWeek", count = summary.active_week)),
        Some(t!("mueAdmin:users.activeToday", count = summary.active_today)),
        devices,
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
}

impl Render for UsersPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Une relève arrivée se range.
        let read = self.roster.get().map(stamp);
        if read.is_some() && read != self.ranked {
            self.rerank(cx);
        }
        let devices_failed = self.roster.get().is_some_and(|roster| roster.devices.is_none());
        let summary = self.view.get().and_then(|view| view.summary.as_ref());
        let failed = self
            .roster
            .get()
            .and_then(|roster| roster.users.is_none().then_some(roster.error_status.unwrap_or(0)));
        let header = Header::new(t!("admin:usersTitle"))
            .description(sentence(summary.filter(|_| failed.is_none()), devices_failed))
            .action(
                Button::new("users-invite", t!("mueAdmin:users.invite"))
                    .variant(ButtonVariant::Solid)
                    .icon(Icon::UserPlus)
                    .on_click(|_, _, cx: &mut App| route::replace("/admin/invites", cx)),
            );
        let body = match failed {
            Some(status) => grid::error(status, cx),
            None => div()
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(12.0))
                        .child(
                            div()
                                .min_w(px(224.0))
                                .max_w(px(320.0))
                                .flex_1()
                                .child(SearchField::new(&self.search)),
                        )
                        .child(self.filter_group(cx))
                        .child(self.sort_select(cx)),
                )
                .child(grid::grid(self.view.get(), window, cx)),
        };
        div()
            .relative()
            .children(bench::probe("admin.users"))
            .child(header.render(window))
            .child(body)
            .child(
                div()
                    .mt(px(20.0))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(4.0))
                    .child(pan::hint(t!("admin:usersFamilyMoved")))
                    .child(
                        Button::new("users-family-link", t!("admin:usersFamilyMovedLink"))
                            .size(ButtonSize::Small)
                            .variant(ButtonVariant::Ghost)
                            .on_click(|_, _, cx: &mut App| route::replace("/admin/family", cx)),
                    ),
            )
    }
}
