//! Les briques du panneau (`WatchTogetherRows.tsx`) : l'avatar à anneau d'état, la ligne d'un
//! membre, la ligne d'une invitation reçue.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, Rgba, SharedString, StatefulInteractiveElement,
    Styled, div, prelude::FluentBuilder, px, size as size2,
};
use tentacle_client::{WatchTogetherIntent, WtAvatarFace, WtInvite, WtMemberRow};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{i18n, t, theme};

use super::Seat;

/// `#rrggbb` du moteur → couleur ; illisible : l'encre neutre.
fn hex(color: &str) -> Rgba {
    u32::from_str_radix(color.trim_start_matches('#'), 16)
        .map_or(theme::palette().fill_strong, |value| theme::hex_alpha(value, 1.0))
}

/// L'anneau de l'état (`STATUS_RING`) — en dur dans la référence : l'avatar vit aussi sur la vidéo.
fn ring(status: &str) -> Rgba {
    match status {
        "watching" => theme::hex_alpha(0x34D399, 1.0),
        "buffering" => theme::hex_alpha(0xFBBF24, 1.0),
        "error" => theme::hex_alpha(0xF87171, 1.0),
        "offline" => theme::hex_alpha(0xFFFFFF, 0.25),
        _ => theme::hex_alpha(0xFFFFFF, 0.15),
    }
}

/// `WtAvatar` : un rond de `size`, l'initiale blanche sur la couleur du nom, l'anneau de 2 points
/// de l'état ; hors ligne, à 45 %. La photo du compte, si elle vient, couvre l'initiale.
pub fn avatar(face: &WtAvatarFace, status: &str, size: f32) -> Div {
    div()
        .size(px(size + 4.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(ring(status))
        .when(status == "offline", |avatar| avatar.opacity(0.45))
        .child(
            div()
                .size(px(size))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(hex(face.color))
                .text_size(px(size * 0.42))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::hex_alpha(0xFFFFFF, 1.0))
                .child(face.initial.clone())
                // La photo du compte par-dessus l'initiale (qui reste en repli si elle ne vient pas).
                .when_some(face.photo.clone(), |round, photo| {
                    round.relative().child(
                        div().absolute().inset_0().child(
                            ImageBox::new(SharedString::from(photo.clone()), Some(photo))
                                .display_size(size2(px(size), px(size)))
                                .rounded(px(size / 2.0))
                                .placeholder(Placeholder::None),
                        ),
                    )
                }),
        )
}

pub fn member(row: &WtMemberRow, face: &WtAvatarFace, cx: &mut Context<Seat>) -> Div {
    let p = theme::palette();
    let name = if row.is_self {
        format!("{} ({})", row.member.username, t!("watchTogether:you"))
    } else {
        row.member.username.clone()
    };
    let status = format!("{:?}", row.status).to_lowercase();
    let kicked = row.member.user_id.clone();
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(16.0))
        .py(px(10.0))
        .child(avatar(face, &status, 32.0).mx(px(-2.0)))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            // Coupé, le nom se lit entier au survol (`title={name}`, H-6).
                            tentacle_gpui_kit::components::clipped(
                                gpui::ElementId::Name(format!("wt-member-{}", row.member.user_id).into()),
                                name,
                            )
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_primary),
                        )
                        .when(row.member.is_host, |line| line.child(host_chip())),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(p.text_tertiary)
                        .child(i18n::tr(&format!("watchTogether:{}", row.label_key))),
                ),
        )
        .when(row.can_kick && !row.is_self, |line| {
            line.child(
                div()
                    .id(gpui::ElementId::Name(format!("wt-kick-{kicked}").into()))
                    .h(px(32.0))
                    .px(px(13.0))
                    .flex()
                    .items_center()
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.status_error_fg)
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::palette().danger_surface))
                    .tooltip(tentacle_gpui_kit::components::tip(t!("watchTogether:kick")))
                    .child(t!("watchTogether:kick"))
                    .on_click(cx.listener(move |seat, _, _, cx| {
                        seat.ask(
                            WatchTogetherIntent::SessionKick {
                                user_id: kicked.clone(),
                            },
                            cx,
                        );
                    })),
            )
        })
}

/// `chip chip-accent h-5 px-1.5 text-[10px] uppercase tracking-wide` : « HÔTE ».
fn host_chip() -> Div {
    let p = theme::palette();
    div()
        .h(px(20.0))
        .px(px(6.0))
        .flex()
        .flex_none()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.accent_soft)
        .text_size(px(10.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.accent)
        .child(t!("watchTogether:host").to_uppercase())
}

pub fn invite(invite: &WtInvite, busy: bool, cx: &mut Context<Seat>) -> Div {
    let p = theme::palette();
    let said = match &invite.item_name {
        Some(title) => t!(
            "watchTogether:invitedByWithItem",
            name = invite.from_username.clone(),
            title = title.clone()
        ),
        None => t!("watchTogether:invitedBy", name = invite.from_username.clone()),
    };
    let accept = invite.invite_id.clone();
    let decline = invite.invite_id.clone();
    div()
        .px(px(16.0))
        .py(px(12.0))
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(said),
        )
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .gap(px(8.0))
                .child(
                    Button::new(
                        gpui::ElementId::Name(format!("wt-accept-{accept}").into()),
                        t!("watchTogether:accept"),
                    )
                    .variant(ButtonVariant::Solid)
                    .size(ButtonSize::Small)
                    .disabled(busy)
                    .on_click(cx.listener(move |seat, _, _, cx| {
                        let id = accept.clone();
                        seat.ask(
                            WatchTogetherIntent::SessionRespond {
                                invite_id: id,
                                accept: true,
                            },
                            cx,
                        );
                        seat.close(cx);
                    })),
                )
                .child(
                    Button::new(
                        gpui::ElementId::Name(format!("wt-decline-{decline}").into()),
                        t!("watchTogether:decline"),
                    )
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .disabled(busy)
                    .on_click(cx.listener(move |seat, _, _, cx| {
                        let id = decline.clone();
                        seat.ask(
                            WatchTogetherIntent::SessionRespond {
                                invite_id: id,
                                accept: false,
                            },
                            cx,
                        );
                    })),
                ),
        )
}

/// Un membre dans la modale de salle (`RoomMemberRow.tsx`) : avatar de 36, nom, rôle, ce qu'il
/// fait ; l'hôte expulse par le rond (`icon-btn h-9 w-9`, survol rouge).
pub fn room_member<V: HasSeat + 'static>(row: &WtMemberRow, face: &WtAvatarFace, cx: &mut Context<V>) -> Div {
    let p = theme::palette();
    let name = if row.is_self {
        format!("{} ({})", row.member.username, t!("watchTogether:you"))
    } else {
        row.member.username.clone()
    };
    let status = format!("{:?}", row.status).to_lowercase();
    let kicked = row.member.user_id.clone();
    div()
        .min_h(px(56.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .rounded(theme::RADIUS_MD)
        .px(px(8.0))
        .py(px(8.0))
        .child(avatar(face, &status, 36.0).mx(px(-2.0)))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_primary)
                        .child(tentacle_gpui_kit::components::clipped(
                            gpui::ElementId::Name(format!("wt-room-member-{}", row.member.user_id).into()),
                            name,
                        ))
                        .when(row.member.is_host, |line| line.child(host_chip())),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(i18n::tr(&format!("watchTogether:{}", row.label_key))),
                ),
        )
        .when(row.can_kick && !row.is_self, |line| {
            let group = format!("wt-room-kick-{kicked}");
            line.child(
                div()
                    .id(gpui::ElementId::Name(group.clone().into()))
                    .group(group.clone())
                    .size(px(36.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .cursor_pointer()
                    .hover(|style| style.bg(theme::palette().danger_surface))
                    .tooltip(tentacle_gpui_kit::components::tip(t!("watchTogether:kick")))
                    .child(
                        tentacle_gpui_kit::icon(tentacle_gpui_kit::Icon::UserMinus, px(16.0), p.text_secondary)
                            .group_hover(group, |style| style.text_color(theme::palette().status_error_fg)),
                    )
                    .on_click(cx.listener(move |view: &mut V, _, _, cx| {
                        let user_id = kicked.clone();
                        view.seat().update(cx, |seat, cx| {
                            seat.ask(WatchTogetherIntent::SessionKick { user_id }, cx)
                        });
                    })),
            )
        })
}

/// Une vue qui tient la séance (la modale de salle).
pub trait HasSeat {
    fn seat(&self) -> gpui::Entity<Seat>;
}
