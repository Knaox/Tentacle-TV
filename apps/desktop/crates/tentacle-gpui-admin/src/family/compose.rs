//! La fenêtre « Composer une famille » (et « Ajouter un compte à la famille de … ») : chercher
//! un compte, le cocher, désigner le propriétaire, donner un rôle à chaque membre. Un compte déjà
//! dans une famille se montre grisé avec la sienne. Ce qui empêche de partir (personne n'est
//! propriétaire, trop de profils) est dit par le moteur (`compose_problem`) ; le serveur revérifie.
use std::time::Duration;

use gpui::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Task, WeakEntity, Window, div, px,
};
use tentacle_client::{
    ADMIN_CANDIDATES_SEARCH_DELAY_MS, AdminFamiliesAnswer, AdminFamiliesIntent, AdminFamilyCandidate, AdminMemberDraft,
    AdminMemberRole, FamilyAnswer,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, InputEvent, InputState, modal};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{engine, t};

use super::families::{FamiliesSection, ask, refusal_text};

#[derive(Clone)]
pub(super) enum Mode {
    Compose {
        max: usize,
    },
    Add {
        family_id: String,
        owner: String,
        room: usize,
    },
}

pub struct ComposeDialog {
    pub(super) mode: Mode,
    pub(super) section: WeakEntity<FamiliesSection>,
    pub(super) query: Entity<InputState>,
    pub(super) candidates: Option<Result<Vec<AdminFamilyCandidate>, ()>>,
    pub(super) picked: Vec<AdminMemberDraft>,
    pub(super) owner: Option<String>,
    pub(super) error: Option<SharedString>,
    pub(super) pending: bool,
    _typing: Subscription,
    _search: Option<Task<()>>,
}

pub fn open_compose(section: WeakEntity<FamiliesSection>, max: usize, cx: &mut gpui::App) {
    open(section, Mode::Compose { max }, cx);
}

pub fn open_add(
    section: WeakEntity<FamiliesSection>,
    family_id: String,
    owner: String,
    room: usize,
    cx: &mut gpui::App,
) {
    open(section, Mode::Add { family_id, owner, room }, cx);
}

fn open(section: WeakEntity<FamiliesSection>, mode: Mode, cx: &mut gpui::App) {
    modal::open(cx, 560.0, move |window, cx| {
        cx.new(|cx| {
            let query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("familyAdmin:searchPlaceholder")));
            let typing = cx.subscribe(&query, |dialog: &mut ComposeDialog, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    dialog.search(Duration::from_millis(ADMIN_CANDIDATES_SEARCH_DELAY_MS), cx);
                }
            });
            let mut dialog = ComposeDialog {
                mode,
                section,
                query,
                candidates: None,
                picked: Vec::new(),
                owner: None,
                error: None,
                pending: false,
                _typing: typing,
                _search: None,
            };
            dialog.search(Duration::ZERO, cx);
            dialog
        })
        .into()
    });
}

impl ComposeDialog {
    fn search(&mut self, delay: Duration, cx: &mut Context<Self>) {
        let query = self.query.read(cx).value().trim().to_owned();
        let client = engine::client(cx);
        self._search = Some(cx.spawn(async move |dialog, cx| {
            cx.background_executor().timer(delay).await;
            let read = match client
                .ask(ask(AdminFamiliesIntent::AdminFamilyCandidates { query }))
                .await
            {
                Ok(FamilyAnswer::AdminFamilies(AdminFamiliesAnswer::AdminFamilyCandidates(list))) => Ok(list),
                _ => Err(()),
            };
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.candidates = Some(read);
                cx.notify();
            });
        }));
    }

    pub(super) fn adding(&self) -> bool {
        matches!(self.mode, Mode::Add { .. })
    }

    pub(super) fn toggle(&mut self, candidate: &AdminFamilyCandidate, cx: &mut Context<Self>) {
        let id = candidate.user_id.clone();
        if self.owner.as_deref() == Some(id.as_str()) {
            self.owner = None;
        } else if let Some(at) = self.picked.iter().position(|member| member.user_id == id) {
            self.picked.remove(at);
        } else {
            if self.adding() {
                self.picked.clear();
            }
            self.picked.push(AdminMemberDraft {
                user_id: id,
                role: AdminMemberRole::Member,
                create_guests: false,
            });
        }
        cx.notify();
    }

    /// « Propriétaire » : ce compte passe des membres au propriétaire (l'ancien redevient membre).
    pub(super) fn make_owner(&mut self, id: String, cx: &mut Context<Self>) {
        self.picked.retain(|member| member.user_id != id);
        if let Some(previous) = self.owner.replace(id) {
            self.picked.insert(
                0,
                AdminMemberDraft {
                    user_id: previous,
                    role: AdminMemberRole::Member,
                    create_guests: false,
                },
            );
        }
        cx.notify();
    }

    pub(super) fn set_role(&mut self, id: &str, role: AdminMemberRole, cx: &mut Context<Self>) {
        if let Some(member) = self.picked.iter_mut().find(|member| member.user_id == id) {
            member.role = role;
            cx.notify();
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        if self.pending || self.problem().is_some() {
            return;
        }
        let intent = match &self.mode {
            Mode::Compose { .. } => AdminFamiliesIntent::AdminCreateFamily {
                owner_user_id: self.owner.clone().unwrap_or_default(),
                members: self.picked.clone(),
            },
            Mode::Add { family_id, .. } => AdminFamiliesIntent::AdminAddFamilyMember {
                family_id: family_id.clone(),
                member: self.picked[0].clone(),
            },
        };
        self.pending = true;
        self.error = None;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |dialog, cx| {
            let answer = client.ask(ask(intent)).await;
            let _ = dialog.update(cx, |dialog, cx| {
                dialog.pending = false;
                match answer {
                    Ok(FamilyAnswer::AdminFamilies(AdminFamiliesAnswer::AdminFamiliesChanged(view))) => {
                        let _ = dialog.section.update(cx, |section, cx| section.show(*view, cx));
                        modal::close(cx);
                    }
                    Ok(_) => dialog.error = Some(t!("familyAdmin:error_generic").into()),
                    Err(refused) => dialog.error = Some(refusal_text(&refused.code)),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for ComposeDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let title = match &self.mode {
            Mode::Compose { .. } => t!("familyAdmin:composeTitle"),
            Mode::Add { owner, .. } => t!("familyAdmin:addTitle", name = owner.clone()),
        };
        let mut list = div()
            .id("compose-candidates")
            .max_h(px(320.0))
            .overflow_y_scroll()
            .flex()
            .flex_col();
        match self.candidates.clone() {
            None => list = list.child(div().p(px(8.0)).text_color(p.text_tertiary).child(t!("common:loading"))),
            Some(Err(())) => {
                list = list.child(
                    div()
                        .p(px(8.0))
                        .text_color(p.status_error_fg)
                        .child(t!("familyAdmin:candidatesError")),
                )
            }
            Some(Ok(found)) if found.is_empty() => {
                list = list.child(
                    div()
                        .p(px(8.0))
                        .text_color(p.text_tertiary)
                        .child(t!("familyAdmin:noCandidate")),
                );
            }
            Some(Ok(found)) => {
                for (index, candidate) in found.iter().enumerate() {
                    list = list.child(self.row(index, candidate, cx));
                }
            }
        }
        let chosen = self.picked.len() + usize::from(self.owner.is_some());
        let problem = self.problem();
        let note = match problem.as_deref() {
            Some(text) if !text.is_empty() => text.to_owned(),
            _ => t!("familyAdmin:selected", count = chosen),
        };
        let submit = Button::new(
            "compose-submit",
            if self.pending {
                t!("familyAdmin:saving")
            } else if self.adding() {
                t!("familyAdmin:add")
            } else {
                t!("familyAdmin:create")
            },
        )
        .variant(ButtonVariant::Solid)
        .disabled(self.pending || problem.is_some())
        .on_click(cx.listener(|dialog, _, _, cx| dialog.submit(cx)));
        div()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .text_scale(theme::title_at(theme::TitleSize::D3, px(1440.0)))
                    .text_color(p.text_primary)
                    .child(title),
            )
            .children((!self.adding()).then(|| {
                div()
                    .text_size(px(14.0))
                    .line_height(px(22.0))
                    .text_color(p.text_secondary)
                    .child(t!("familyAdmin:composeHint"))
            }))
            .child(Field::new(&self.query).label(t!("familyAdmin:search")))
            .child(list)
            .children(
                self.error
                    .clone()
                    .map(|error| div().text_size(px(14.0)).text_color(p.status_error_fg).child(error)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(13.0))
                            .text_color(p.text_tertiary)
                            .child(note),
                    )
                    .child(
                        Button::new("compose-cancel", t!("familyAdmin:cancel"))
                            .variant(ButtonVariant::Soft)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(submit),
            )
    }
}
