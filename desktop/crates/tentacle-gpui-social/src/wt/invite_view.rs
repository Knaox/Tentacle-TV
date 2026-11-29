//! INVITER une ou plusieurs personnes (`InviteView.tsx`) : en ligne d'abord ; la sélection en
//! pastilles au-dessus de la liste ; déjà invité : grisé ; une fois envoyées, retour à la salle.
//! La liste et son ordre viennent du moteur (`inviteCandidates`).
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{
    InvitableUser, WatchTogetherAnswer, WatchTogetherIntent, WtAvatarFace, WtInviteCandidate as InviteCandidate,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, eyebrow, skeleton, tip, toast};
use tentacle_gpui_kit::engine::{self, Loadable};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, i18n, icon, t};

use super::room::{RoomModal, View};
use super::rows;

pub fn render(modal: &RoomModal, cx: &mut Context<RoomModal>) -> Div {
    let p = theme::palette();
    let header = div()
        .flex()
        .items_start()
        .gap(px(8.0))
        .px(px(16.0))
        .pb(px(12.0))
        .pt(px(20.0))
        .child(
            div()
                .id("wt-invite-back")
                .size(px(36.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .cursor_pointer()
                .hover(|style| style.bg(theme::palette().fill_subtle))
                .tooltip(tip(t!("watchTogether:back")))
                .child(icon(Icon::ArrowLeft, px(20.0), p.text_secondary))
                .on_click(cx.listener(|modal, _, window, cx| modal.show(View::Room { fresh: false }, window, cx))),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .pt(px(4.0))
                .child(
                    div()
                        .text_scale(theme::HEADING_3)
                        .font_family(theme::FONT_DISPLAY)
                        .text_color(p.text_primary)
                        .child(t!("watchTogether:inviteTitle")),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(13.0))
                        .line_height(px(21.0))
                        .text_color(p.text_tertiary)
                        .child(i18n::tr(modal.invite_hint(cx))),
                ),
        );
    let mut chips = div().flex().flex_wrap().gap(px(6.0));
    for user in &modal.selected {
        chips = chips.child(chip(modal, user, cx));
    }
    let search = div()
        .px(px(24.0))
        .pb(px(12.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(Field::new(&modal.query))
        .when(!modal.selected.is_empty(), |search| search.child(chips));
    let list = div()
        .id("wt-invite-list")
        .min_h(px(128.0))
        .flex_1()
        .overflow_y_scroll()
        .px(px(16.0))
        .pb(px(12.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(list(modal, cx));
    let count = modal.selected.len();
    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .px(px(24.0))
        .py(px(16.0))
        .child(
            div()
                .text_size(px(13.0))
                .text_color(p.text_tertiary)
                .child(if count > 0 {
                    t!("watchTogether:selectedCount", count = count)
                } else {
                    String::new()
                }),
        )
        .child(
            Button::new(
                "wt-invite-send",
                if count > 0 {
                    t!("watchTogether:sendInvitesCount", count = count)
                } else {
                    t!("watchTogether:sendInvites")
                },
            )
            .variant(ButtonVariant::Solid)
            .icon(if modal.sending {
                Icon::CircleNotchBold
            } else {
                Icon::PaperPlaneTilt
            })
            .disabled(count == 0)
            .on_click(cx.listener(|modal, _, _, cx| send(modal, cx))),
        );
    div()
        .flex()
        .flex_col()
        .min_h_0()
        .child(header)
        .child(search)
        .child(list)
        .child(footer)
}

fn list(modal: &RoomModal, cx: &mut Context<RoomModal>) -> Div {
    let p = theme::palette();
    match modal.candidates.state() {
        Loadable::Loading => (0..3usize).fold(div().px(px(8.0)).flex().flex_col().gap(px(8.0)), |list, index| {
            list.child(skeleton(
                ("wt-invite-wait", index),
                px(400.0),
                px(48.0),
                theme::RADIUS_MD,
            ))
        }),
        Loadable::Ready(candidates) if !candidates.is_empty() => {
            let online: Vec<&InviteCandidate> = candidates.iter().filter(|c| c.user.is_online).collect();
            let offline: Vec<&InviteCandidate> = candidates.iter().filter(|c| !c.user.is_online).collect();
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .children(section(modal, t!("watchTogether:online"), &online, cx))
                .children(section(modal, t!("watchTogether:offline"), &offline, cx))
        }
        _ => div()
            .py(px(32.0))
            .text_center()
            .text_size(px(14.0))
            .text_color(p.text_tertiary)
            .child(t!("watchTogether:noUsersFound")),
    }
}

fn section(modal: &RoomModal, label: String, users: &[&InviteCandidate], cx: &mut Context<RoomModal>) -> Option<Div> {
    if users.is_empty() {
        return None;
    }
    let mut block = div().child(eyebrow(label).mb(px(4.0)).px(px(8.0)));
    for candidate in users {
        let selected = modal.selected.iter().any(|user| user.id == candidate.user.id);
        block = block.child(user_row(candidate, selected, cx));
    }
    Some(block)
}

/// Une personne (`min-h-14 rounded-field px-2 py-2`) : avatar à l'anneau en ligne / hors ligne,
/// nom, état, la case ; choisie : `--accent-soft`.
fn user_row(candidate: &InviteCandidate, selected: bool, cx: &mut Context<RoomModal>) -> impl gpui::IntoElement {
    let p = theme::palette();
    let user = candidate.user.clone();
    let invited = candidate.invited;
    let face = candidate.face.clone();
    let state = if invited {
        t!("watchTogether:alreadyInvited")
    } else if user.is_online {
        t!("watchTogether:online")
    } else {
        t!("watchTogether:offline")
    };
    let status = if user.is_online { "watching" } else { "offline" };
    div()
        .id(gpui::ElementId::Name(format!("wt-invite-{}", user.id).into()))
        .min_h(px(56.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .rounded(theme::RADIUS_MD)
        .px(px(8.0))
        .py(px(8.0))
        .relative()
        .children(tentacle_gpui_kit::bench::probe(format!("wt.invite.{}", user.id)))
        .when(selected, |row| row.bg(p.accent_soft))
        .when(!selected && !invited, |row| {
            row.cursor_pointer()
                .hover(|style| style.bg(theme::palette().fill_subtle))
        })
        .child(rows::avatar(&face, status, 36.0).when(invited, |avatar| avatar.opacity(0.5)))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if invited { p.text_tertiary } else { p.text_primary })
                        .child(user.name.clone()),
                )
                .child(div().text_size(px(12.0)).text_color(p.text_tertiary).child(state)),
        )
        .when(!invited, |row| {
            row.child(div().mr(px(4.0)).child(tentacle_gpui_kit::components::check(selected)))
        })
        .when(!invited, |row| {
            row.on_click(cx.listener(move |modal, _, _, cx| toggle(modal, &user, cx)))
        })
}

/// Une pastille de la sélection (`btn btn-sm btn-accent`) : avatar de 24, nom, croix.
fn chip(modal: &RoomModal, user: &InvitableUser, cx: &mut Context<RoomModal>) -> impl gpui::IntoElement {
    let p = theme::palette();
    // Le visage de la liste (photo comprise) ; l'initiale si la recherche l'a sortie de la liste.
    let face = modal
        .candidates
        .get()
        .and_then(|list| list.iter().find(|candidate| candidate.user.id == user.id))
        .map_or_else(|| WtAvatarFace::of(&user.name), |candidate| candidate.face.clone());
    let removed = user.clone();
    div()
        .id(gpui::ElementId::Name(format!("wt-chip-{}", user.id).into()))
        .h(px(32.0))
        .pl(px(4.0))
        .pr(px(10.0))
        .flex()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.accent_soft)
        .cursor_pointer()
        .text_size(px(13.0))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.text_primary)
        .tooltip(tip(t!("watchTogether:removeSelection", name = user.name.clone())))
        .child(rows::avatar(&face, "none", 24.0))
        .child(user.name.clone())
        .child(icon(Icon::X, px(14.0), p.text_tertiary))
        .on_click(cx.listener(move |modal, _, _, cx| toggle(modal, &removed, cx)))
}

fn toggle(modal: &mut RoomModal, user: &InvitableUser, cx: &mut Context<RoomModal>) {
    match modal.selected.iter().position(|chosen| chosen.id == user.id) {
        Some(index) => {
            modal.selected.remove(index);
        }
        None => modal.selected.push(user.clone()),
    }
    cx.notify();
}

/// Les invitations partent ; l'avis « N invitations envoyées », puis la salle.
fn send(modal: &mut RoomModal, cx: &mut Context<RoomModal>) {
    if modal.selected.is_empty() || modal.sending {
        return;
    }
    modal.sending = true;
    let users = modal.selected.clone();
    let client = engine::client(cx);
    cx.spawn(async move |modal, cx| {
        let answer = client.ask(WatchTogetherIntent::SessionInvite { users }).await;
        let _ = modal.update(cx, |modal, cx| {
            modal.sending = false;
            match answer {
                Ok(WatchTogetherAnswer::SessionInvite(count)) => {
                    toast::show(cx, t!("watchTogether:invitesSent", count = count));
                    modal.selected.clear();
                    modal.view = View::Room { fresh: false };
                    modal.seat.update(cx, |seat, cx| seat.refresh(cx));
                }
                _ => toast::show(cx, i18n::tr("watchTogether:errorGeneric")),
            }
            cx.notify();
        });
    })
    .detach();
    cx.notify();
}
