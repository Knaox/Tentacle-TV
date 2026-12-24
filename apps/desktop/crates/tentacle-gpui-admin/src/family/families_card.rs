//! Une famille du serveur : sur sa ligne, ses visages, son propriétaire, le compte des profils contre la
//! limite ; dépliée, chaque membre (rôle, « peut créer des profils invités », son code PIN posé ou non, « Retirer »),
//! les profils invités, puis « Ajouter un compte » et « Dissoudre ». Chaque geste passe par le
//! moteur et la carte se redessine d'après la liste qu'il rend — jamais d'après le clic.
use gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminFamiliesIntent, AdminFamiliesView, AdminFamilyCard, AdminFamilyProfile, AdminMemberRole};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, ConfirmSpec, IconButton, Segmented, confirm_dialog, modal,
};
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::families::FamiliesSection;
use crate::kit::{self, Tone};
use crate::pan;
use crate::switch::switch;

/// Les visages montrés sur la ligne d'une famille.
const FACES: usize = 6;

fn role_key(role: AdminMemberRole) -> &'static str {
    match role {
        AdminMemberRole::Member => "member",
        AdminMemberRole::Parent => "parent",
    }
}

impl FamiliesSection {
    /// Une confirmation (retirer, dissoudre), puis le geste ; la fenêtre se ferme sur la réponse.
    fn confirm(&self, spec: ConfirmSpec, intent: AdminFamiliesIntent, cx: &mut Context<Self>) {
        let me = cx.entity().downgrade();
        confirm_dialog(cx, spec, move |_, _, cx| {
            let intent = intent.clone();
            modal::close(cx);
            let _ = me.update(cx, |section, cx| section.act(intent, cx));
        });
    }

    fn member_row(&self, family: &AdminFamilyCard, member: &AdminFamilyProfile, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let owner = member.kind == "owner";
        let pin = if member.has_pin {
            kit::pill(Tone::Success, t!("familyAdmin:pinSet"), true)
        } else {
            kit::pill(Tone::Neutral, t!("familyAdmin:pinMissing"), true)
        };
        let mut row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .py(px(10.0))
            .child(kit::face(&member.name, 34.0))
            .child(
                div()
                    .min_w(px(120.0))
                    .flex_1()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(pan::name(member.name.clone()).truncate())
                    .children(owner.then(|| kit::pill(Tone::Brand, t!("familyAdmin:ownerLabel"), true)))
                    .child(pin),
            );
        if owner {
            return row;
        }
        let (family_id, user_id) = (family.id.clone(), member.user_id.clone());
        let me = cx.entity().downgrade();
        let role = {
            let (family_id, user_id, me) = (family_id.clone(), user_id.clone(), me.clone());
            Segmented::new(SharedString::from(format!("family-role-{family_id}-{user_id}")))
                .option("member", t!("familyAdmin:role_member"))
                .option("parent", t!("familyAdmin:role_parent"))
                .selected(role_key(member.role))
                .on_select(move |key, _, cx| {
                    let role = if key == "parent" {
                        AdminMemberRole::Parent
                    } else {
                        AdminMemberRole::Member
                    };
                    let intent = AdminFamiliesIntent::AdminSetFamilyMember {
                        family_id: family_id.clone(),
                        user_id: user_id.clone(),
                        role: Some(role),
                        create_guests: None,
                    };
                    let _ = me.update(cx, |section, cx| section.act(intent, cx));
                })
        };
        let guests_on = member.create_guests;
        let guests = {
            let (family_id, user_id) = (family_id.clone(), user_id.clone());
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(13.0))
                .text_color(p.text_secondary)
                .child(switch(
                    SharedString::from(format!("family-guests-{family_id}-{user_id}")),
                    guests_on,
                    self.busy,
                    true,
                    cx.listener(move |section, _, _, cx| {
                        let intent = AdminFamiliesIntent::AdminSetFamilyMember {
                            family_id: family_id.clone(),
                            user_id: user_id.clone(),
                            role: None,
                            create_guests: Some(!guests_on),
                        };
                        section.act(intent, cx);
                    }),
                ))
                .child(t!("familyAdmin:createGuests"))
        };
        let name = member.name.clone();
        let remove = IconButton::new(SharedString::from(format!("family-remove-{user_id}")), Icon::Trash)
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Ghost)
            .title(t!("familyAdmin:removeMember", name = name.clone()))
            .disabled(self.busy)
            .on_click(cx.listener(move |section, _, _, cx| {
                let spec = ConfirmSpec {
                    title: t!("familyAdmin:removeTitle", name = name.clone()).into(),
                    message: t!("familyAdmin:removeMessage").into(),
                    confirm: t!("familyAdmin:remove").into(),
                    cancel: t!("familyAdmin:cancel").into(),
                    danger: true,
                };
                let intent = AdminFamiliesIntent::AdminRemoveFamilyMember {
                    family_id: family_id.clone(),
                    user_id: user_id.clone(),
                };
                section.confirm(spec, intent, cx);
            }));
        row = row.child(role).child(guests).child(remove);
        row
    }

    pub(super) fn card(
        &self,
        index: usize,
        family: &AdminFamilyCard,
        view: &AdminFamiliesView,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let mut members = div().flex().flex_col();
        for (position, member) in family.members.iter().enumerate() {
            let row = self.member_row(family, member, cx);
            members = members.child(if position == 0 {
                row
            } else {
                row.border_t_1().border_color(p.border_subtle)
            });
        }
        let guests = if family.guests.is_empty() {
            t!("familyAdmin:guestsNone")
        } else {
            let names: Vec<String> = family
                .guests
                .iter()
                .map(|guest| match &guest.created_by_name {
                    Some(by) => format!("{} ({})", guest.name, t!("familyAdmin:guestBy", name = by.clone())),
                    None => guest.name.clone(),
                })
                .collect();
            names.join(" · ")
        };
        let owner_name = family.owner_name.clone();
        let dissolve_id = family.id.clone();
        let dissolve = Button::new(
            SharedString::from(format!("family-dissolve-{index}")),
            t!("familyAdmin:dissolve"),
        )
        .variant(ButtonVariant::Danger)
        .size(ButtonSize::Small)
        .disabled(self.busy)
        .on_click(cx.listener(move |section, _, _, cx| {
            let spec = ConfirmSpec {
                title: t!("familyAdmin:dissolveTitle", name = owner_name.clone()).into(),
                message: t!("familyAdmin:dissolveMessage").into(),
                confirm: t!("familyAdmin:dissolve").into(),
                cancel: t!("familyAdmin:cancel").into(),
                danger: true,
            };
            let intent = AdminFamiliesIntent::AdminDissolveFamily {
                family_id: dissolve_id.clone(),
            };
            section.confirm(spec, intent, cx);
        }));
        let me = cx.entity().downgrade();
        let (add_id, add_owner, room) = (
            family.id.clone(),
            family.owner_name.clone(),
            view.max_profiles.saturating_sub(family.profiles),
        );
        let add = (family.has_room && view.enabled).then(|| {
            Button::new(
                SharedString::from(format!("family-add-{index}")),
                t!("familyAdmin:addMember"),
            )
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .icon(Icon::UserPlus)
            .disabled(self.busy)
            .on_click(move |_, _, cx| super::compose::open_add(me.clone(), add_id.clone(), add_owner.clone(), room, cx))
        });
        let open = self.open.contains(&family.id);
        let faces = pan::stacked_faces(
            family
                .members
                .iter()
                .map(|member| member.name.as_str())
                .chain(family.guests.iter().map(|guest| guest.name.as_str()))
                .take(FACES)
                .map(|name| kit::face(name, 38.0)),
        );
        let toggled = family.id.clone();
        let head = div()
            .id(SharedString::from(format!("family-open-{index}")))
            .relative()
            .children(bench::probe(format!("family-open-{index}")))
            .cursor_pointer()
            .on_click(cx.listener(move |section, _, _, cx| {
                if !section.open.remove(&toggled) {
                    section.open.insert(toggled.clone());
                }
                cx.notify();
            }))
            .child(pan::line(
                Some(faces.into_any_element()),
                t!("mueAdmin:family.of", name = family.owner_name.clone()),
                Some(t!("familyAdmin:profiles", count = family.profiles, max = view.max_profiles).into()),
                Some(
                    icon(
                        if open { Icon::CaretUp } else { Icon::CaretDown },
                        px(16.0),
                        p.text_tertiary,
                    )
                    .into_any_element(),
                ),
            ));
        div().child(head).when(open, |card| {
            card.child(
                div()
                    .mb(px(14.0))
                    .rounded(px(14.0))
                    .bg(p.fill_subtle)
                    .px(px(16.0))
                    .py(px(8.0))
                    .child(members)
                    .child(
                        pan::hint(format!("{} : {guests}", t!("familyAdmin:guestsTitle")))
                            .py(px(10.0))
                            .border_t_1()
                            .border_color(p.border_subtle),
                    )
                    .child(
                        div()
                            .py(px(8.0))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(div().flex().children(add))
                            .child(dissolve),
                    ),
            )
        })
    }
}
