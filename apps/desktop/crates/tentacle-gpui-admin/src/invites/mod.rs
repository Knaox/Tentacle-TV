//! Admin › Invitations : les filtres à compteurs (toutes, actives, expirées, épuisées), une invitation en
//! grand et les autres à côté, la suppression confirmée. La page vient du moteur
//! (`admin.invitesPage` : statuts, jauges, dates en mots) ; la suppression passe par `admin.call`.
mod card;
mod dialog;

use std::time::Duration;

use gpui::{
    AnyElement, AnyView, App, AppContext, Context, Div, ElementId, IntoElement, ParentElement, Render, Styled, Window,
    div, prelude::FluentBuilder, px,
};
use tentacle_client::{
    AdminAnswer, AdminCallMethod, AdminIntent, AdminInviteRow, AdminInviteStatus, AdminInvitesPage, Client, Refused,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Chip, modal, skeleton};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::{Icon, bench, engine, i18n, t};

use crate::kit::{self, Header, Tone};
use crate::pan;
use crate::screen::{narrow, room};

const FILTERS: [&str; 4] = ["all", "active", "expired", "exhausted"];

pub struct InvitesPage {
    page: Resource<AdminInvitesPage>,
    filter: &'static str,
    pub(crate) copied: Option<String>,
    pub(crate) highlight: Option<String>,
    /// L'invitation montrée en grand ; `None` : la première active.
    pub(crate) chosen: Option<String>,
}

pub fn page(_: &mut Window, cx: &mut App) -> AnyView {
    cx.new(InvitesPage::new).into()
}

async fn load(client: Client) -> Result<AdminInvitesPage, Refused> {
    let intent = AdminIntent::InvitesPage {
        locale: i18n::current_lang().code().to_owned(),
        tz_offset_minutes: tentacle_gpui_kit::device::tz_offset_minutes(),
    };
    match client.ask(intent).await? {
        AdminAnswer::InvitesPage(page) => Ok(*page),
        _ => Err(Refused::internal()),
    }
}

/// Le message de la confirmation : une invitation active prévient, les comptes créés restent.
fn delete_message(row: &AdminInviteRow) -> String {
    let first = if row.card.status == AdminInviteStatus::Active {
        t!("adminInvites:deleteActive")
    } else {
        t!("adminInvites:deleteInactive")
    };
    let used = &row.card.used_by;
    if used.is_empty() {
        return first;
    }
    let mut names = used.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    if used.len() > 5 {
        names.push_str(", …");
    }
    format!("{first} {}", t!("adminInvites:deleteKeepsAccounts", names = names))
}

impl InvitesPage {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            page: Resource::remembered(
                cx,
                QueryKey::new("admin.invites", &tentacle_gpui_kit::i18n::current_lang().code()),
                |page| &mut page.page,
                load,
            ),
            filter: "all",
            copied: None,
            highlight: None,
            chosen: None,
        }
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.page.reload(cx, |page| &mut page.page, load);
    }

    /// « Copié » pendant 2 s sur le bouton de la carte.
    pub(crate) fn mark_copied(&mut self, id: String, cx: &mut Context<Self>) {
        self.copied = Some(id.clone());
        cx.notify();
        cx.spawn(async move |page, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            let _ = page.update(cx, |page, cx| {
                if page.copied.as_deref() == Some(id.as_str()) {
                    page.copied = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Une invitation vient d'être créée : la page se relit, sa carte s'allume 2,6 s.
    pub(crate) fn created(&mut self, id: String, cx: &mut Context<Self>) {
        self.filter = "all";
        self.chosen = Some(id.clone());
        self.highlight = Some(id.clone());
        self.reload(cx);
        cx.spawn(async move |page, cx| {
            cx.background_executor().timer(Duration::from_millis(2600)).await;
            let _ = page.update(cx, |page, cx| {
                if page.highlight.as_deref() == Some(id.as_str()) {
                    page.highlight = None;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn ask_delete(&mut self, row: AdminInviteRow, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        let message = delete_message(&row);
        modal::open(cx, 400.0, move |_, cx| {
            cx.new(|_| crate::confirm::Confirm {
                title: t!("adminInvites:deleteTitle"),
                body: message,
                confirm: t!("adminInvites:deleteConfirm"),
                on_confirm: Box::new(move |cx: &mut App| {
                    let path = format!("/api/invites/{}", row.card.id);
                    let client = engine::client(cx);
                    let weak = weak.clone();
                    cx.spawn(async move |cx| {
                        let intent = AdminIntent::Call {
                            method: AdminCallMethod::Delete,
                            path,
                            body: None,
                        };
                        let ok = matches!(client.ask(intent).await, Ok(AdminAnswer::Call(_)));
                        cx.update(|cx| {
                            card::said(ok, cx);
                            let _ = weak.update(cx, |page, cx| page.reload(cx));
                        });
                    })
                    .detach();
                }),
            })
            .into()
        });
    }
}

impl InvitesPage {
    /// « Nouvelle invitation » (`btn btn-solid`, le « + »).
    fn new_button(&self, cx: &mut Context<Self>) -> Button {
        Button::new("invites-new", t!("adminInvites:newInvite"))
            .variant(ButtonVariant::Solid)
            .icon(Icon::Plus)
            .on_click(cx.listener(|_, _, _, cx| dialog::open(cx.entity().downgrade(), cx)))
    }
}

impl InvitesPage {
    fn filters(&self, page: &AdminInvitesPage, cx: &mut Context<Self>) -> Div {
        div().flex().flex_wrap().gap(px(8.0)).children(FILTERS.map(|key| {
            let count = page
                .counts
                .iter()
                .find(|(known, _)| known == key)
                .map_or(0, |(_, count)| *count);
            Chip::new(
                ElementId::Name(format!("invites-filter-{key}").into()),
                t!(&format!("adminInvites:filter_{key}")),
            )
            .count(count as usize)
            .on(key == self.filter)
            .on_click(cx.listener(move |page, _, _, cx| {
                page.filter = key;
                page.chosen = None;
                cx.notify();
            }))
        }))
    }

    /// L'invitation en grand et, à côté, les autres.
    fn split(&self, rows: &[&AdminInviteRow], window: &Window, cx: &mut Context<Self>) -> Div {
        let chosen = self
            .chosen
            .as_deref()
            .and_then(|id| rows.iter().position(|row| row.card.id == id))
            .or_else(|| rows.iter().position(|row| row.card.status == AdminInviteStatus::Active))
            .unwrap_or(0);
        let others: Vec<AnyElement> = rows
            .iter()
            .enumerate()
            .filter(|(index, _)| *index != chosen)
            .map(|(_, row)| card::line(row, cx).into_any_element())
            .collect();
        let (room, narrow) = (room(window), narrow(window));
        // `.two` : 1,6 pour l'invitation, 1 pour les autres.
        let large = if narrow {
            room
        } else {
            (room - pan::BETWEEN) * (1.6 / 2.6)
        };
        let aside = (!others.is_empty()).then(|| {
            pan::pan()
                .py(px(8.0))
                .min_w_0()
                .when(!narrow, |aside| aside.flex_1())
                .when(narrow, |aside| aside.w(room))
                .child(pan::lines(others))
        });
        div()
            .flex()
            .items_start()
            .gap(pan::BETWEEN)
            .when(narrow, |split| split.flex_col())
            .child(card::hero(rows[chosen], large, self, cx).flex_none())
            .children(aside)
    }
}

impl Render for InvitesPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut header = Header::new(t!("adminInvites:title")).description(t!("adminInvites:description"));
        let state = self.page.state().clone();
        let body = match &state {
            Loadable::Loading => pan::columns(2).children((0..2usize).map(|index| {
                skeleton(
                    ("invite-wait", index),
                    room(window) / 2.0 - pan::BETWEEN,
                    px(260.0),
                    px(18.0),
                )
            })),
            Loadable::Failed(_) => kit::notice(Tone::Error, None, t!("adminInvites:loadError")),
            // REC-23 : l'enveloppe dans son rond de marque, le bouton dessous.
            Loadable::Ready(page) if page.rows.is_empty() => pan::pan().child(crate::empty::empty_with_icon(
                Icon::EnvelopeSimple,
                t!("adminInvites:emptyTitle"),
                t!("adminInvites:emptyDescription"),
                Some(self.new_button(cx).into_any_element()),
            )),
            Loadable::Ready(page) => {
                let visible: Vec<&AdminInviteRow> = page
                    .rows
                    .iter()
                    .filter(|row| self.filter == "all" || card::status_key(row.card.status) == self.filter)
                    .collect();
                let list = if visible.is_empty() {
                    pan::pan()
                        .py(px(32.0))
                        .flex()
                        .justify_center()
                        .child(pan::hint(t!(&format!("adminInvites:emptyFilter_{}", self.filter))))
                } else {
                    self.split(&visible, window, cx)
                };
                div().child(self.filters(page, cx)).child(list.mt(px(16.0)))
            }
        };
        if matches!(&state, Loadable::Ready(page) if !page.rows.is_empty()) {
            header = header.action(self.new_button(cx));
        }
        div()
            .relative()
            .children(bench::probe("admin.invites"))
            .child(header.render(window))
            .child(body)
    }
}
