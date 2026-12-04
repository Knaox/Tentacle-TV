//! Une ligne de la fenêtre de composition : la case, le rond, le nom et où il est déjà ; puis,
//! coché, « Propriétaire » (ou la pastille) et le rôle d'un membre. Un compte déjà dans une famille
//! est grisé et ne se coche pas. Et ce qui empêche la composition de partir (`compose_problem`).
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminFamilyCandidate, AdminMemberRole, ComposeProblem, compose_problem};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Segmented, check};
use tentacle_gpui_kit::{t, theme};

use super::compose::{ComposeDialog, Mode};
use crate::kit;

impl ComposeDialog {
    pub(super) fn row(
        &self,
        index: usize,
        candidate: &AdminFamilyCandidate,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let p = theme::palette();
        let id = candidate.user_id.clone();
        let is_owner = self.owner.as_deref() == Some(id.as_str());
        let member = self.picked.iter().find(|member| member.user_id == id).cloned();
        let included = is_owner || member.is_some();
        let free = candidate.free();
        let caption = match (candidate.family_role.as_deref(), &candidate.family_owner_name) {
            (Some("owner"), _) => Some(t!("familyAdmin:inFamily_owner")),
            (Some(_), Some(owner)) => Some(t!("familyAdmin:inFamily_member", name = owner.clone())),
            _ => candidate.is_administrator.then(|| t!("familyAdmin:administrator")),
        };
        let mut controls = div().flex().items_center().gap(px(8.0));
        if included && !self.adding() {
            let owner_id = id.clone();
            controls = controls.child(if is_owner {
                kit::pill_plain(kit::Tone::Brand, t!("familyAdmin:ownerLabel"), true).into_any_element()
            } else {
                Button::new(
                    SharedString::from(format!("compose-owner-{index}")),
                    t!("familyAdmin:makeOwner"),
                )
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .title(t!("familyAdmin:makeOwnerOf", name = candidate.name.clone()))
                .on_click(cx.listener(move |dialog, _, _, cx| {
                    // Le clic ne descend pas à la ligne (qui décocherait le compte).
                    cx.stop_propagation();
                    dialog.make_owner(owner_id.clone(), cx)
                }))
                .into_any_element()
            });
        }
        if let Some(member) = member {
            let me = cx.entity().downgrade();
            let role_id = id.clone();
            controls = controls.child(
                Segmented::new(SharedString::from(format!("compose-role-{index}")))
                    .option("member", t!("familyAdmin:role_member"))
                    .option("parent", t!("familyAdmin:role_parent"))
                    .selected(if member.role == AdminMemberRole::Parent {
                        "parent"
                    } else {
                        "member"
                    })
                    .on_select(move |key, _, cx| {
                        let role = if key == "parent" {
                            AdminMemberRole::Parent
                        } else {
                            AdminMemberRole::Member
                        };
                        cx.stop_propagation();
                        let _ = me.update(cx, |dialog, cx| dialog.set_role(&role_id, role, cx));
                    }),
            );
        }
        let candidate_for_click = candidate.clone();
        div()
            .id(SharedString::from(format!("compose-candidate-{index}")))
            .flex()
            .items_center()
            .gap(px(12.0))
            .px(px(8.0))
            .py(px(8.0))
            .rounded(theme::RADIUS_MD)
            .when(free, |row| {
                row.cursor_pointer()
                    .hover(|style| style.bg(theme::palette().fill_subtle))
                    .on_click(cx.listener(move |dialog, _, _, cx| dialog.toggle(&candidate_for_click, cx)))
            })
            .child(div().opacity(if free { 1.0 } else { 0.4 }).child(check(included)))
            .child(kit::initial_avatar(&candidate.name, 32.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(if free { p.text_primary } else { p.text_tertiary })
                            .child(candidate.name.clone()),
                    )
                    .children(
                        caption.map(|caption| div().text_size(px(12.0)).text_color(p.text_tertiary).child(caption)),
                    ),
            )
            .child(controls)
    }

    /// Ce qui empêche de partir, en mots ; `Some("")` : rien de choisi (le bouton se grise, sans phrase).
    pub(super) fn problem(&self) -> Option<String> {
        match &self.mode {
            Mode::Compose { max } => {
                compose_problem(self.owner.as_deref(), &self.picked, *max).map(|problem| match problem {
                    ComposeProblem::Empty => String::new(),
                    ComposeProblem::PickOwner => t!("familyAdmin:pickOwner"),
                    ComposeProblem::TooMany => t!("familyAdmin:tooMany", max = max),
                    ComposeProblem::Duplicate => t!("familyAdmin:error_generic"),
                })
            }
            Mode::Add { room, .. } if self.picked.is_empty() || *room == 0 => Some(String::new()),
            Mode::Add { .. } => None,
        }
    }
}
