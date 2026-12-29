//! Panneau fermé : le ROND (le visage de qui a écrit et le compte des non-lus, immobile). D'office il se range dans la
//! marge droite de la page, à sa taille : aucun bouton n'y passe ; traîné ailleurs, il a ses 52. Toujours : la PILE des bulles à
//! l'écran — messages (les miens compris), GIF animés, rafales d'emojis (`wt/bubbles/`, demande 2 du
//! 05/12) —, posée d'après la place du chat. Elle remplace les aperçus (`MessageToastLayer`) et les voies
//! de réactions (`ReactionLayer`) d'avant.
use gpui::{
    AnyElement, App, Context, Div, InteractiveElement, ParentElement, Styled, Window, div, prelude::FluentBuilder, px,
};
use tentacle_client::ChatView;
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::{Icon, icon, playback, t, theme};

use super::{Chat, ChatHandle, Skin};
use crate::wt::bubbles::{self, ChatSpot, Ink};
use crate::wt::{face_of, rows::portrait};

/// Le rond : rien de neuf, le signe de la discussion ; un message attend, le visage de qui l'a écrit et le compte.
pub(super) fn bubble(view: &ChatView, skin: &Skin, side: f32, cx: &mut Context<Chat>) -> Div {
    let waits = view.unread > 0;
    let from = view.rows.iter().rev().find(|row| !row.is_self && !row.is_admin);
    let face = from.filter(|_| waits).map(|row| {
        let face = face_of(&row.message.user_id, &row.message.username, cx);
        portrait(&face, side - 8.0, None)
    });
    // Rangée, elle est petite : son compte aussi, sans cacher le visage.
    let badge = if side < 40.0 {
        (16.0, 4.0, 10.5)
    } else {
        (21.0, 6.0, 12.0)
    };
    let count = waits.then(|| {
        div()
            .absolute()
            .top(px(-3.0))
            .right(px(-3.0))
            .min_w(px(badge.0))
            .h(px(badge.0))
            .px(px(badge.1))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(skin.mine_fill())
            .text_size(px(badge.2))
            .line_height(px(badge.2 + 3.0))
            .font_weight(theme::WEIGHT_650)
            .text_color(skin.mine_ink())
            .child(if view.unread > 99 {
                "99+".to_owned()
            } else {
                view.unread.to_string()
            })
    });
    div().child(
        div()
            .id("wt-chat-bubble")
            .relative()
            .size(px(side))
            .title(t!("watchTogether:chatTitle"))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(skin.capsule)
            .shadow(skin.edge())
            .cursor_pointer()
            .children(tentacle_gpui_kit::bench::probe("wt-chat-bubble"))
            .map(|bubble| match face {
                Some(face) => bubble.child(face),
                None => bubble.child(icon(
                    Icon::ChatCircleText,
                    px(if side < 40.0 { 18.0 } else { 22.0 }),
                    skin.fg,
                )),
            })
            .children(count)
            .on_mouse_down(
                gpui::MouseButton::Left,
                cx.listener(|chat, event: &gpui::MouseDownEvent, _, cx| {
                    chat.grab(super::placement::GrabKind::Move, true, event, cx)
                }),
            )
            // Un relâcher dans la même image que l'appui (clic bref) : la surface de capture n'est pas
            // encore peinte, c'est la bulle qui le reçoit.
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|chat, _, window, cx| chat.release(window, cx)),
            ),
    )
}

/// La pile des bulles, posée dans le calque du chat d'après sa place : la bulle, ou le panneau DESSINÉ.
pub(super) fn layers(view: &ChatView, skin: &Skin, chat: &Chat, window: &mut Window, cx: &mut App) -> Vec<AnyElement> {
    let viewport = window.viewport_size();
    let spot = ChatSpot {
        window_w: f32::from(viewport.width),
        window_h: f32::from(viewport.height),
        right: super::RIGHT - f32::from(chat.place.offset.x),
        bottom: super::BOTTOM - f32::from(chat.place.offset.y),
        panel: (view.open && !chat.hidden)
            .then(|| (f32::from(chat.place.size.width), f32::from(chat.place.size.height))),
        controls: skin.on_video && playback::player_controls_visible(),
    };
    // Dans la salle, le fil est sous les yeux : seuls les GIF et les emojis volent, au-dessus des fauteuils.
    let hall = super::super::page::shown(cx);
    let spot = if hall {
        ChatSpot {
            right: 74.0,
            bottom: spot.window_h * 0.5,
            panel: None,
            ..spot
        }
    } else {
        spot
    };
    let ink = Ink {
        capsule: skin.capsule,
        fg: skin.fg,
        fg2: skin.fg2,
        edge: skin.edge(),
    };
    bubbles::layer(spot, ink, hall, window, cx).into_iter().collect()
}

/// La démonstration du menu de débogage (`wt/bubbles/demo.rs`) : le chat posé sur une séance factice
/// (le groupe « demo », sans fil), pour que la bulle et la pile se dessinent sans serveur ; `false` l'ôte.
/// `open` : le panneau ouvert d'office (un clic le demanderait au moteur, qui n'a pas de séance).
pub(in crate::wt) fn demo_view(on: bool, open: bool, cx: &mut App) {
    let Some(chat) = cx.try_global::<ChatHandle>().map(|handle| handle.0.clone()) else {
        return;
    };
    chat.update(cx, |chat, cx| {
        chat.view = on.then(|| ChatView {
            group_id: Some("demo".to_owned()),
            rows: Vec::new(),
            first_unread_id: None,
            unread: 0,
            open,
            toasts: Vec::new(),
            bursts: Vec::new(),
            typing: None,
            quick_reactions: Vec::new(),
            held: 0,
            message_max: 0,
        });
        cx.notify();
    });
    cx.refresh_windows();
}
