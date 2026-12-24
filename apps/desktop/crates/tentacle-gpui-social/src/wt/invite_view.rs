//! INVITER une ou plusieurs personnes : en ligne d'abord ; la sélection en pastilles au-dessus de la liste ;
//! déjà invité : grisé. La liste et son ordre viennent du moteur (`inviteCandidates`).
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{
    InvitableUser, WatchTogetherAnswer, WatchTogetherIntent, WtAvatarFace, WtInviteCandidate as InviteCandidate,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Field, TitleSize, cap, modal, skeleton, tip, title, toast};
use tentacle_gpui_kit::engine::{self, Loadable};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, i18n, icon, t};

use super::invite_sheet::InviteSheet;
use super::rows;

pub fn render(sheet: &InviteSheet, cx: &mut Context<InviteSheet>) -> Div {
    let p = theme::palette();
    let header = div()
        .px(px(26.0))
        .pt(px(26.0))
        .pb(px(16.0))
        .child(title(t!("watchTogether:inviteTitle"), TitleSize::D2).max_width(px(460.0)))
        .child(
            div()
                .mt(px(8.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(i18n::tr(sheet.hint(cx))),
        );
    let mut chips = div().flex().flex_wrap().gap(px(6.0));
    for user in &sheet.selected {
        chips = chips.child(chip(sheet, user, cx));
    }
    let search = div()
        .px(px(26.0))
        .pb(px(12.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(Field::new(&sheet.query))
        .when(!sheet.selected.is_empty(), |search| search.child(chips));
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
        .child(list(sheet, cx));
    let count = sheet.selected.len();
    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .px(px(26.0))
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
            .variant(ButtonVariant::Play)
            .icon(if sheet.sending {
                Icon::CircleNotchBold
            } else {
                Icon::PaperPlaneTilt
            })
            .disabled(count == 0)
            .on_click(cx.listener(|sheet, _, _, cx| send(sheet, cx))),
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

fn list(sheet: &InviteSheet, cx: &mut Context<InviteSheet>) -> Div {
    let p = theme::palette();
    match sheet.candidates.state() {
        Loadable::Loading => (0..3usize).fold(div().px(px(10.0)).flex().flex_col().gap(px(8.0)), |list, index| {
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
                .children(section(sheet, t!("watchTogether:online"), &online, cx))
                .children(section(sheet, t!("watchTogether:offline"), &offline, cx))
        }
        _ => div()
            .py(px(32.0))
            .text_center()
            .text_size(px(14.0))
            .text_color(p.text_tertiary)
            .child(t!("watchTogether:noUsersFound")),
    }
}

fn section(
    sheet: &InviteSheet,
    label: String,
    users: &[&InviteCandidate],
    cx: &mut Context<InviteSheet>,
) -> Option<Div> {
    if users.is_empty() {
        return None;
    }
    let mut block = div().child(cap(label).mb(px(4.0)).px(px(10.0)));
    for candidate in users {
        let selected = sheet.selected.iter().any(|user| user.id == candidate.user.id);
        block = block.child(user_row(candidate, selected, cx));
    }
    Some(block)
}

/// Une personne (`min-h-14 rounded-field px-2 py-2`) : avatar à l'anneau en ligne / hors ligne,
/// nom, état, la case ; choisie : `--accent-soft`.
fn user_row(candidate: &InviteCandidate, selected: bool, cx: &mut Context<InviteSheet>) -> impl gpui::IntoElement {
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
    let online = user.is_online.then(|| theme::hex(0x34D399));
    div()
        .id(gpui::ElementId::Name(format!("wt-invite-{}", user.id).into()))
        .min_h(px(56.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .rounded(px(14.0))
        .px(px(10.0))
        .py(px(8.0))
        .relative()
        .children(tentacle_gpui_kit::bench::probe(format!("wt.invite.{}", user.id)))
        .when(selected, |row| row.bg(p.accent_soft))
        .when(!selected && !invited, |row| {
            row.cursor_pointer()
                .hover(|style| style.bg(theme::palette().fill_subtle))
        })
        .child(rows::portrait(&face, 38.0, online).when(invited || !user.is_online, |face| face.opacity(0.5)))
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
            row.on_click(cx.listener(move |sheet, _, _, cx| toggle(sheet, &user, cx)))
        })
}

/// Une pastille de la sélection (`btn btn-sm btn-accent`) : avatar de 24, nom, croix.
fn chip(sheet: &InviteSheet, user: &InvitableUser, cx: &mut Context<InviteSheet>) -> impl gpui::IntoElement {
    let p = theme::palette();
    // Le visage de la liste (photo comprise) ; l'initiale si la recherche l'a sortie de la liste.
    let face = sheet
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
        .child(rows::portrait(&face, 24.0, None))
        .child(user.name.clone())
        .child(icon(Icon::X, px(14.0), p.text_tertiary))
        .on_click(cx.listener(move |sheet, _, _, cx| toggle(sheet, &removed, cx)))
}

fn toggle(sheet: &mut InviteSheet, user: &InvitableUser, cx: &mut Context<InviteSheet>) {
    match sheet.selected.iter().position(|chosen| chosen.id == user.id) {
        Some(index) => {
            sheet.selected.remove(index);
        }
        None => sheet.selected.push(user.clone()),
    }
    cx.notify();
}

/// Les invitations partent ; l'avis « N invitations envoyées », puis la salle.
fn send(sheet: &mut InviteSheet, cx: &mut Context<InviteSheet>) {
    if sheet.selected.is_empty() || sheet.sending {
        return;
    }
    sheet.sending = true;
    let users = sheet.selected.clone();
    let client = engine::client(cx);
    cx.spawn(async move |sheet, cx| {
        let answer = client.ask(WatchTogetherIntent::SessionInvite { users }).await;
        let _ = sheet.update(cx, |sheet, cx| {
            sheet.sending = false;
            match answer {
                Ok(WatchTogetherAnswer::SessionInvite(count)) => {
                    toast::show(cx, t!("watchTogether:invitesSent", count = count));
                    sheet.selected.clear();
                    sheet.seat.update(cx, |seat, cx| seat.refresh(cx));
                    modal::close(cx);
                }
                _ => toast::failed(cx, i18n::tr("watchTogether:errorGeneric")),
            }
            cx.notify();
        });
    })
    .detach();
    cx.notify();
}
