//! Le PANNEAU de la barre (`WatchTogetherPanel.tsx` dans son `FloatingLayer`, `ui-menu w-96 !p-0`) :
//! les invitations reçues, la salle (membres, invitations en attente, inviter, voir le groupe,
//! quitter), « ailleurs » (rejoindre ici), ou l'état vide et « Créer un groupe ».
use gpui::{
    Anchor, AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, point, prelude::FluentBuilder, px,
};
use tentacle_client::{WatchTogetherIntent, WtSessionView};
use tentacle_gpui_kit::components::{self, Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, page, t, theme};

use super::{Seat, rows};

const WIDTH: f32 = 384.0;
const GAP: f32 = 8.0;

pub fn render(seat: &mut Seat, _: &mut Window, cx: &mut Context<Seat>) -> AnyElement {
    let Some(anchor) = seat.anchor else {
        return div().into_any_element();
    };
    // Au pied de la colonne : il s'ouvre à sa droite et monte, son bas à la hauteur de sa ligne.
    let bottom = anchor.bottom();
    let max_height = (bottom - px(GAP)).max(px(160.0));
    // Une surface de VERRE du kit (CEF : `lg-menu lg-menu-wide`, rayon du verre 22 — `--lg-radius-lg`).
    // Ce qui défile est DEDANS : la matière de la plaque reste en place.
    let mut body_of = div().id("wt-panel-body").min_h_0().overflow_y_scroll();
    if let Some(view) = seat.view.clone() {
        body_of = body_of
            .child(header(&view))
            .children(invites(&view, seat.busy, cx))
            .child(body(&view, seat, cx));
    }
    let content = glass::surface("wt-panel", GlassSpec::surface().radius(24.0))
        .w(px(WIDTH))
        .max_h(max_height)
        .flex()
        .flex_col()
        .overflow_hidden()
        .plate(px(24.0), Grade::Deep)
        .shadow(theme::shadow_dropdown())
        .children(bench::probe("wt.panel"))
        .child(body_of);
    components::floating(
        "wt-panel-layer",
        Anchor::BottomLeft,
        point(page::place().left + px(GAP), bottom),
        content,
        cx.listener(|seat, _, _, cx| {
            if !components::modal::is_open(cx) {
                seat.close(cx);
            }
        }),
    )
    .into_any_element()
}

fn separator(element: Div) -> Div {
    element.border_b_1().border_color(theme::palette().border_subtle)
}

fn header(view: &WtSessionView) -> Div {
    let p = theme::palette();
    separator(div())
        .flex()
        .items_center()
        .justify_between()
        .px(px(16.0))
        .py(px(12.0))
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(15.0))
                .line_height(px(22.5))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("watchTogether:title")),
        )
        .when_some(view.room.as_ref(), |header, room| {
            header.child(
                div()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_quaternary)
                    .child(t!("watchTogether:membersCount", count = room.members.len())),
            )
        })
}

fn invites(view: &WtSessionView, busy: bool, cx: &mut Context<Seat>) -> Option<Div> {
    if view.invites.is_empty() {
        return None;
    }
    let mut section = separator(div()).child(
        components::eyebrow(t!("watchTogether:invitations"))
            .px(px(16.0))
            .pt(px(12.0)),
    );
    for invite in &view.invites {
        section = section.child(rows::invite(invite, busy, cx));
    }
    Some(section)
}

fn body(view: &WtSessionView, seat: &Seat, cx: &mut Context<Seat>) -> AnyElement {
    if view.room.is_some() {
        return room(view, seat, cx).into_any_element();
    }
    if let Some(label) = &view.elsewhere_label {
        let params: Vec<(&str, String)> = label
            .params
            .iter()
            .flatten()
            .map(|(name, value)| (*name, value.as_str().map_or_else(|| value.to_string(), str::to_owned)))
            .collect();
        // Le moteur rend la clé SANS son espace (`WtLabel`) : on la préfixe, comme `notices.rs`.
        return centered(i18n::tr_with(&format!("watchTogether:{}", label.key), &params), None)
            .child(primary(
                "wt-join-here",
                Icon::DoorOpen,
                t!("watchTogether:elsewhereJoinHere"),
                seat.busy,
                cx.listener(|seat, _, _, cx| {
                    seat.ask(WatchTogetherIntent::SessionJoinHere, cx);
                    seat.close(cx);
                }),
            ))
            .into_any_element();
    }
    let hint = if view.may_create {
        "watchTogether:noGroupHint"
    } else {
        "watchTogether:joinOnlyHint"
    };
    let empty = centered(t!("watchTogether:noGroup"), Some(i18n::tr(hint)));
    // En direct (SyncPlay) : le salon des groupes du Jellyfin, d'où l'on rejoint ou crée.
    if super::feature(cx, "watchTogether.syncplay") {
        return empty
            .child(
                div().mt(px(16.0)).w_full().child(
                    Button::new("wt-open-lobby", t!("watchTogether:direct.openLobby"))
                        .variant(ButtonVariant::Soft)
                        .full_width()
                        .on_click(cx.listener(|seat, _, _, cx| {
                            seat.close(cx);
                            super::lobby::open(cx.entity(), cx);
                        })),
                ),
            )
            .into_any_element();
    }
    if !view.may_create {
        return empty.into_any_element();
    }
    let label = if seat.busy {
        t!("watchTogether:creating")
    } else {
        t!("watchTogether:createGroup")
    };
    let name = view.self_name.clone().unwrap_or_default();
    empty
        .child(primary(
            "wt-create",
            Icon::PlusBold,
            label,
            seat.busy,
            cx.listener(move |seat, _, _, cx| {
                let intent = WatchTogetherIntent::SessionCreate {
                    item_id: None,
                    group_name: name.clone(),
                };
                seat.ask(intent, cx);
            }),
        ))
        .into_any_element()
}

/// Le bloc centré de l'état vide et d'« ailleurs » (`px-4 py-6 text-center`).
fn centered(said: String, hint: Option<String>) -> Div {
    let p = theme::palette();
    div()
        .px(px(16.0))
        .py(px(24.0))
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .text_center()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(said),
        )
        .when_some(hint, |block, hint| {
            block.child(
                div()
                    .mt(px(6.0))
                    .text_center()
                    .text_size(px(12.0))
                    .line_height(px(19.5))
                    .text_color(p.text_quaternary)
                    .child(hint),
            )
        })
}

/// `btn btn-solid flex-1 mt-4 w-full` : l'action principale, pleine largeur, icône de 16.
fn primary(
    id: &'static str,
    which: Icon,
    label: String,
    busy: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> Div {
    div().mt(px(16.0)).w_full().child(
        Button::new(id, label)
            .variant(ButtonVariant::Solid)
            .icon(which)
            .disabled(busy)
            .full_width()
            .on_click(on_click),
    )
}

fn room(view: &WtSessionView, seat: &Seat, cx: &mut Context<Seat>) -> Div {
    let p = theme::palette();
    let mut members = div().id("wt-members").max_h(px(288.0)).overflow_y_scroll().py(px(4.0));
    for (row, face) in view.member_rows.iter().zip(view.member_faces.iter()) {
        members = members.child(rows::member(row, face, cx));
    }
    if !view.pending_invites.is_empty() {
        members = members.child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .px(px(16.0))
                .py(px(8.0))
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(icon(Icon::Hourglass, px(14.0), p.text_tertiary))
                .child(t!(
                    "watchTogether:pendingInvitesCount",
                    count = view.pending_invites.len()
                )),
        );
    }
    let actions = div()
        .flex()
        .gap(px(8.0))
        .when(view.may_invite, |actions| {
            actions.child(
                div().flex_1().min_w_0().child(
                    Button::new("wt-invite", t!("watchTogether:invite"))
                        .variant(ButtonVariant::Solid)
                        .icon(Icon::UserPlus)
                        .full_width()
                        .on_click(cx.listener(|seat, _, _, cx| {
                            seat.close(cx);
                            super::room::open(cx.entity(), super::room::View::Invite, cx);
                        })),
                ),
            )
        })
        .child(
            div().flex_1().min_w_0().child(
                Button::new("wt-open-room", t!("watchTogether:openRoom"))
                    .variant(ButtonVariant::Soft)
                    .icon(Icon::DoorOpen)
                    .full_width()
                    .on_click(cx.listener(|seat, _, _, cx| {
                        seat.close(cx);
                        super::room::open(cx.entity(), super::room::View::Room { fresh: false }, cx);
                    })),
            ),
        );
    let leave = Button::new("wt-leave", t!("watchTogether:leaveGroup"))
        .variant(ButtonVariant::Ghost)
        .size(ButtonSize::Small)
        .icon(Icon::SignOut)
        .disabled(seat.busy)
        .full_width()
        .on_click(cx.listener(|seat, _, _, cx| {
            seat.ask(WatchTogetherIntent::SessionLeave, cx);
            seat.close(cx);
        }));
    div().child(members).child(
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .p(px(12.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .children(super::affinity::panel_entry(cx, super::close))
            .child(actions)
            .child(leave),
    )
}
