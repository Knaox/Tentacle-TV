//! LE BOUTON « Discussion » DU LECTEUR : il est au lecteur, le lien passe par la barre du kit
//! (`BarAction::GroupChat`). Ici : quand il est proposé, ce qu'il ouvre, ses non-lus, son état.
use gpui::{App, Context};
use tentacle_gpui_kit::bar::{self, BarAction};

use super::{Chat, ChatHandle};

pub(super) fn provide(cx: &mut App) {
    bar::provide_when(cx, BarAction::GroupChat, in_group, |_, _, cx| {
        if let Some(chat) = cx.try_global::<ChatHandle>().map(|handle| handle.0.clone()) {
            chat.update(cx, |chat, cx| {
                let open = chat.view.as_ref().is_some_and(|view| view.open);
                chat.set_open(!open, cx);
            });
        }
    });
}

/// Un groupe qui a une discussion ?
pub(super) fn in_group(cx: &App) -> bool {
    cx.try_global::<ChatHandle>()
        .and_then(|handle| handle.0.read(cx).view.as_ref()?.group_id.as_ref())
        .is_some()
}

impl Chat {
    pub(super) fn tell_bar(&self, cx: &mut Context<Self>) {
        let open = self.view.as_ref().is_some_and(|view| view.open);
        let unread = self.view.as_ref().map_or(0, |view| view.unread);
        bar::set_open(cx, BarAction::GroupChat, open);
        bar::set_badge(cx, BarAction::GroupChat, unread as usize);
    }
}
