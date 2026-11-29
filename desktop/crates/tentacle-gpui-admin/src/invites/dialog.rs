//! « Nouvelle invitation » (`NewInviteDialog.tsx`) : combien de personnes (1, 5, 10), pour combien
//! de temps (1, 3, 7, 30 jours), le résumé que le moteur rédige (`admin.inviteDraft`), « Créer » ;
//! puis « Invitation prête » : le lien, « Copier le lien », l'échéance, l'avertissement d'un lien
//! qui ne sort pas du réseau local. « Autre » : la saisie libre (`dialog/custom.rs`), validée par
//! le moteur AVANT l'envoi — son erreur se dit sous le champ dès qu'il a du contenu.
use gpui::{
    App, AppContext, ClipboardItem, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, WeakEntity, Window, div, prelude::FluentBuilder, px,
};
use tentacle_client::{
    AdminAnswer, AdminIntent, AdminInviteCreated, AdminInviteDraft, AdminInviteDraftResult, Client, Refused,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, InputEvent, InputState, modal};
use tentacle_gpui_kit::engine::Resource;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, i18n, route, t};

use super::InvitesPage;
use crate::kit::{self, Tone};

const USES: [u32; 3] = [1, 5, 10];
const DAYS: [u32; 4] = [1, 3, 7, 30];

mod custom;
mod parts;
mod ready;
use parts::{chip, header, label};

pub struct NewInvite {
    page: WeakEntity<InvitesPage>,
    draft: AdminInviteDraft,
    result: Resource<AdminInviteDraftResult>,
    pending: bool,
    failed: bool,
    created: Option<AdminInviteCreated>,
    copied: bool,
    /// « Autre » : le nombre de personnes, puis la durée, tapés.
    custom_uses: gpui::Entity<InputState>,
    custom_expiry: gpui::Entity<InputState>,
    /// Un envoi a été tenté : les erreurs se montrent même sur un champ vide.
    submitted: bool,
}

pub fn open(page: WeakEntity<InvitesPage>, cx: &mut App) {
    modal::open(cx, 500.0, move |window, cx| {
        cx.new(|cx| NewInvite::new(page, window, cx)).into()
    });
}

fn plural(key: &str, count: u32) -> String {
    let form = if count == 1 { "one" } else { "other" };
    t!(&format!("adminInvites:{key}_{form}"), count = count)
}

async fn resolve(client: Client, draft: AdminInviteDraft) -> Result<AdminInviteDraftResult, Refused> {
    let intent = AdminIntent::InviteDraft {
        draft,
        locale: i18n::current_lang().code().to_owned(),
        tz_offset_minutes: tentacle_gpui_kit::device::tz_offset_minutes(),
    };
    match client.ask(intent).await? {
        AdminAnswer::InviteDraft(result) => Ok(result),
        _ => Err(Refused::internal()),
    }
}

impl NewInvite {
    fn new(page: WeakEntity<InvitesPage>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Chaque frappe d'une saisie libre refait le brouillon (le résumé et l'erreur suivent).
        let mut typed = |placeholder: &str, uses: bool| {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder.to_owned()));
            cx.subscribe_in(
                &input,
                window,
                move |dialog: &mut Self, state, event: &InputEvent, _, cx| {
                    if let InputEvent::Change = event {
                        let text = state.read(cx).value().to_string();
                        if uses {
                            dialog.draft.custom_uses = text;
                        } else {
                            dialog.draft.custom_expiry = text;
                        }
                        dialog.redraft(cx);
                    }
                },
            )
            .detach();
            input
        };
        let (custom_uses, custom_expiry) = (typed("1 – 100", true), typed("", false));
        let draft = AdminInviteDraft {
            uses: Some(1),
            custom_uses: String::new(),
            expiry_hours: Some(72),
            custom_expiry: String::new(),
            custom_in_days: true,
        };
        let asked = draft.clone();
        Self {
            page,
            draft,
            result: Resource::load(cx, |dialog| &mut dialog.result, move |client| resolve(client, asked)),
            pending: false,
            failed: false,
            created: None,
            copied: false,
            custom_uses,
            custom_expiry,
            submitted: false,
        }
    }

    fn redraft(&mut self, cx: &mut Context<Self>) {
        let asked = self.draft.clone();
        self.result
            .reload(cx, |dialog| &mut dialog.result, move |client| resolve(client, asked));
        cx.notify();
    }

    fn create(&mut self, cx: &mut Context<Self>) {
        let Some((max_uses, expires_in_hours)) = self
            .result
            .get()
            .and_then(|result| Some((result.max_uses?, result.expires_in_hours?)))
        else {
            // Rien à envoyer : les erreurs se montrent, même sur un champ laissé vide.
            self.submitted = true;
            cx.notify();
            return;
        };
        if self.pending {
            return;
        }
        self.pending = true;
        let client = tentacle_gpui_kit::engine::client(cx);
        cx.spawn(async move |dialog, cx| {
            let intent = AdminIntent::InviteCreate {
                max_uses,
                expires_in_hours,
                locale: i18n::current_lang().code().to_owned(),
                tz_offset_minutes: tentacle_gpui_kit::device::tz_offset_minutes(),
            };
            let answer = client.ask(intent).await;
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match answer {
                    Ok(AdminAnswer::InviteCreate(invite)) => {
                        let id = invite.id.clone();
                        dialog.created = Some(invite);
                        let _ = dialog.page.update(cx, |page, cx| page.created(id, cx));
                    }
                    _ => dialog.failed = true,
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

impl Render for NewInvite {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(invite) = self.created.clone() {
            return self.ready(&invite, cx).into_any_element();
        }
        let p = theme::palette();
        let mut uses = div().flex().flex_wrap().gap(px(8.0));
        for count in USES {
            uses = uses.child(
                chip(
                    format!("invite-uses-{count}"),
                    count.to_string(),
                    self.draft.uses == Some(count),
                )
                .on_click(cx.listener(move |dialog, _, _, cx| {
                    dialog.draft.uses = Some(count);
                    dialog.redraft(cx);
                })),
            );
        }
        uses = uses.child(
            chip(
                "invite-uses-custom".to_owned(),
                t!("adminInvites:custom"),
                self.draft.uses.is_none(),
            )
            .on_click(cx.listener(|dialog, _, window, cx| {
                dialog.draft.uses = None;
                dialog.custom_uses.update(cx, |state, cx| state.focus(window, cx));
                dialog.redraft(cx);
            })),
        );
        let mut expiry = div().flex().flex_wrap().gap(px(8.0));
        for days in DAYS {
            expiry = expiry.child(
                chip(
                    format!("invite-days-{days}"),
                    plural("days", days),
                    self.draft.expiry_hours == Some(days * 24),
                )
                .on_click(cx.listener(move |dialog, _, _, cx| {
                    dialog.draft.expiry_hours = Some(days * 24);
                    dialog.redraft(cx);
                })),
            );
        }
        expiry = expiry.child(
            chip(
                "invite-days-custom".to_owned(),
                t!("adminInvites:custom"),
                self.draft.expiry_hours.is_none(),
            )
            .on_click(cx.listener(|dialog, _, window, cx| {
                dialog.draft.expiry_hours = None;
                dialog.custom_expiry.update(cx, |state, cx| state.focus(window, cx));
                dialog.redraft(cx);
            })),
        );
        let summary = self
            .result
            .get()
            .and_then(|result| Some((result.max_uses?, result.deadline.clone()?)));
        div()
            .child(header(
                t!("adminInvites:dialogTitle"),
                t!("adminInvites:dialogSubtitle"),
            ))
            .child(
                div()
                    .px(px(24.0))
                    .pb(px(24.0))
                    .pt(px(20.0))
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(
                        div()
                            .child(label(t!("adminInvites:usesLabel")))
                            .child(uses)
                            .children(self.custom_uses_field()),
                    )
                    .child(
                        div()
                            .child(label(t!("adminInvites:expiryLabel")))
                            .child(expiry)
                            .children(self.custom_expiry_field(cx)),
                    )
                    .children(summary.map(|(uses, date)| {
                        div()
                            .rounded(theme::RADIUS_MD)
                            .bg(p.surface_2)
                            .px(px(12.0))
                            .py(px(10.0))
                            .text_size(px(14.0))
                            .text_color(p.text_secondary)
                            .child(t!("adminInvites:summary", people = plural("people", uses), date = date))
                    }))
                    .when(self.failed, |form| {
                        form.child(
                            div()
                                .text_size(px(14.0))
                                .text_color(p.status_error_fg)
                                .child(t!("adminInvites:createFailed")),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .justify_end()
                            .gap(px(8.0))
                            .child(
                                Button::new("invite-cancel", t!("common:cancel"))
                                    .variant(ButtonVariant::Soft)
                                    .on_click(|_, _, cx| modal::close(cx)),
                            )
                            .child(
                                Button::new(
                                    "invite-create",
                                    if self.pending {
                                        t!("adminInvites:creating")
                                    } else {
                                        t!("adminInvites:create")
                                    },
                                )
                                .variant(ButtonVariant::Solid)
                                .disabled(self.pending)
                                .on_click(cx.listener(|dialog, _, _, cx| dialog.create(cx))),
                            ),
                    ),
            )
            .into_any_element()
    }
}
