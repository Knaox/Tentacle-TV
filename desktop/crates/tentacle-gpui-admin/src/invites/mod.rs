//! Admin › Invitations (`AdminInvites.tsx`) : les filtres à compteurs (toutes, actives, expirées,
//! épuisées), les cartes en grille, la suppression confirmée. La page vient du moteur
//! (`admin.invitesPage` : statuts, jauges, dates en mots) ; la suppression passe par `admin.call`.
mod card;
mod dialog;

use std::time::Duration;

use gpui::{
    AnyView, App, AppContext, Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_client::{
    AdminAnswer, AdminCallMethod, AdminIntent, AdminInviteRow, AdminInviteStatus, AdminInvitesPage, Client, Refused,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal, panel, skeleton};
use tentacle_gpui_kit::engine::{Loadable, Resource};
use tentacle_gpui_kit::{Icon, bench, engine, i18n, t, theme};

use crate::kit::{self, Header, Tone};

const FILTERS: [&str; 4] = ["all", "active", "expired", "exhausted"];

pub struct InvitesPage {
    page: Resource<AdminInvitesPage>,
    filter: &'static str,
    pub(crate) copied: Option<String>,
    pub(crate) highlight: Option<String>,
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
            page: Resource::load(cx, |page| &mut page.page, load),
            filter: "all",
            copied: None,
            highlight: None,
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

impl Render for InvitesPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let mut header = Header::new(t!("adminInvites:title"))
            .nav(crate::kit::users_tabs(true))
            .description(t!("adminInvites:description"));
        let state = self.page.state().clone();
        let body = match &state {
            Loadable::Loading => (0..3usize).fold(div().grid().grid_cols(3).gap(px(12.0)), |grid, index| {
                grid.child(skeleton(("invite-wait", index), px(320.0), px(188.0), theme::RADIUS_XL))
            }),
            Loadable::Failed(_) => kit::notice(Tone::Error, None, t!("adminInvites:loadError")),
            // REC-23 : l'enveloppe dans son rond de marque (`MailPlus`), le bouton dessous.
            Loadable::Ready(page) if page.rows.is_empty() => crate::empty::empty_with_icon(
                Icon::EnvelopeSimple,
                t!("adminInvites:emptyTitle"),
                t!("adminInvites:emptyDescription"),
                Some(self.new_button(cx).into_any_element()),
            ),
            Loadable::Ready(page) => {
                let mut filters = div().flex().flex_wrap().gap(px(8.0));
                for key in FILTERS {
                    let on = key == self.filter;
                    let count = page
                        .counts
                        .iter()
                        .find(|(known, _)| known == key)
                        .map_or(0, |(_, count)| *count);
                    filters = filters.child(
                        div()
                            .id(gpui::ElementId::Name(format!("invites-filter-{key}").into()))
                            .h(px(36.0))
                            .px(px(14.0))
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .rounded(theme::RADIUS_PILL)
                            .text_size(px(13.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_pointer()
                            .when(on, |chip| chip.bg(p.surface_4).text_color(p.text_primary))
                            .when(!on, |chip| {
                                chip.bg(p.fill_subtle)
                                    .text_color(p.text_secondary)
                                    .hover(|style| style.bg(theme::palette().fill_soft))
                            })
                            .child(t!(&format!("adminInvites:filter_{key}")))
                            .child(div().text_color(p.text_tertiary).child(count.to_string()))
                            .on_click(cx.listener(move |page, _, _, cx| {
                                page.filter = key;
                                cx.notify();
                            })),
                    );
                }
                let visible: Vec<&AdminInviteRow> = page
                    .rows
                    .iter()
                    .filter(|row| self.filter == "all" || card::status_key(row.card.status) == self.filter)
                    .collect();
                let list = if visible.is_empty() {
                    panel()
                        .mt(px(16.0))
                        .p(px(32.0))
                        .flex()
                        .justify_center()
                        .text_size(px(14.0))
                        .text_color(p.text_tertiary)
                        .child(t!(&format!("adminInvites:emptyFilter_{}", self.filter)))
                } else {
                    visible
                        .into_iter()
                        .fold(div().mt(px(16.0)).grid().grid_cols(3).gap(px(12.0)), |grid, row| {
                            grid.child(card::card(row, self, cx))
                        })
                };
                div().child(filters).child(list)
            }
        };
        if matches!(&state, Loadable::Ready(page) if !page.rows.is_empty()) {
            header = header.action(self.new_button(cx));
        }
        div()
            .children(bench::probe("admin.invites"))
            .child(header.render())
            .child(body)
    }
}
