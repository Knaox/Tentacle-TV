//! LA DISCUSSION DANS LA SALLE (`#cht`) : le même fil, sans cadre, posé dans la page à droite du titre. Tant
//! qu'elle est là, le panneau et sa bulle s'effacent, et ce qui arrive est lu.
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window, div, px,
};
use tentacle_gpui_kit::page;

use super::{Chat, ChatHandle, Skin};

/// La hauteur du fil : tout ce qui reste sous la salle, de trois messages à une vingtaine.
const HEIGHT: (f32, f32) = (150.0, 760.0);
/// Ce que prennent la ligne d'état, les réactions et la saisie.
const FOOT: f32 = 90.0;

pub struct Talk {
    chat: Entity<Chat>,
    /// Le panneau flottant était ouvert en arrivant : il le redevient en partant.
    was_open: bool,
    height: f32,
    _chat: Subscription,
}

impl Talk {
    pub fn new(cx: &mut App) -> Option<Entity<Self>> {
        let chat = cx.try_global::<ChatHandle>().map(|handle| handle.0.clone())?;
        let was_open = chat.read(cx).view.as_ref().is_some_and(|view| view.open);
        Some(cx.new(|cx| {
            // Le moteur tient pour lu ce qui arrive discussion ouverte.
            chat.update(cx, |chat, cx| chat.set_open(true, cx));
            cx.on_release(|talk: &mut Self, cx| {
                let was_open = talk.was_open;
                talk.chat.update(cx, |chat, cx| chat.set_open(was_open, cx));
            })
            .detach();
            Self {
                _chat: cx.observe(&chat, |_, _, cx| cx.notify()),
                chat,
                was_open,
                height: HEIGHT.0,
            }
        }))
    }
}

impl Talk {
    /// La page donne la place qui reste ; à dire avant de poser la discussion.
    pub fn fit(&mut self, room: f32, cx: &mut App) {
        let height = (room - FOOT).clamp(HEIGHT.0, HEIGHT.1);
        if height != self.height {
            self.height = height;
            // Une autre hauteur : le fil se recale sur son dernier message.
            self.chat.update(cx, |chat, _| chat.thread_opens());
        }
    }
}

impl Render for Talk {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Deux cinquièmes de la page à côté du titre ; toute la page dessous.
        let whole = page::width(window) - page::PAD_LEFT - page::PAD_RIGHT;
        let room = if whole >= px(860.0) {
            (whole - px(44.0)) / 2.6
        } else {
            whole
        };
        let height = self.height;
        self.chat.update(cx, |chat, cx| {
            let Some(view) = chat.view.clone().filter(|view| view.group_id.is_some()) else {
                return div().into_any_element();
            };
            let skin = Skin::new(false);
            chat.room = f32::from(room);
            let draft = chat.draft(window, cx);
            let picker = chat.picker(&skin, window, cx);
            let list = chat.messages(&view, room, &skin, window, cx);
            div()
                .w_full()
                .flex()
                .flex_col()
                .children(tentacle_gpui_kit::bench::probe("wt-talk"))
                .child(
                    div()
                        .relative()
                        .h(px(height))
                        .flex()
                        .flex_col()
                        .child(list)
                        .child(chat.status(&view, &skin))
                        .children(picker),
                )
                .child(chat.composer(&view, &skin, &draft, cx))
                .into_any_element()
        })
    }
}
