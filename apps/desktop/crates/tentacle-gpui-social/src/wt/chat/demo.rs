//! La page de BANC du chat (`/dev/chat`, menu de débogage seulement — `TENTACLE_DEBUG_MENU`) : un chat
//! de groupe factice, sans serveur ni compte, pour VOIR ce que le chat dessine — emojis du fil, de la
//! saisie, du sélecteur, des rafales — dans un KWin virtuel (Linux n'a pas de `shot`). La vue est posée
//! sur le chat de l'app ; elle reste en passant à `/dev/lecture` (le chat par-dessus une mire qui joue).
//! Les envois partent au moteur, qui n'a pas de séance : « Doucement » est attendu.
use gpui::{App, AppContext as _, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use serde_json::json;
use tentacle_client::ChatView;
use tentacle_gpui_kit::{debug, route, theme};

use super::{Chat, ChatHandle};

pub(super) const PATH: &str = "/dev/chat";

pub(super) fn install(cx: &mut App) {
    if !debug::wanted() {
        return;
    }
    route::register(cx, PATH, |_, _, _, cx| {
        let view = demo_view();
        if let (Some(view), Some(chat)) = (view, cx.try_global::<ChatHandle>().map(|handle| handle.0.clone())) {
            chat.update(cx, |chat: &mut Chat, cx| {
                chat.view = Some(view);
                cx.notify();
            });
        }
        cx.new(|_| DemoPage).into()
    });
}

/// Le fil d'un soir de séance : emojis seuls, emojis dans le texte, teintes, séquences ZWJ.
fn demo_view() -> Option<ChatView> {
    let row = |id: &str, user: &str, name: &str, text: &str, first: bool, last: bool, emoji_only: bool| {
        json!({
            "message": { "id": id, "userId": user, "username": name, "text": text, "at": 1_765_000_000_000_u64 },
            "isSelf": user == "moi", "isAdmin": false, "first": first, "last": last, "emojiOnly": emoji_only,
        })
    };
    serde_json::from_value(json!({
        "groupId": "banc",
        "rows": [
            row("1", "ami", "Ami", "Ce générique 🔥🔥🔥 j'adore", true, false, false),
            row("2", "ami", "Ami", "😂", false, true, true),
            row("3", "moi", "Knaoxtest", "Trop bien 🐙 ❤️ 👍🏽", true, false, false),
            row("4", "moi", "Knaoxtest", "🎉🧑‍🚀😭", false, true, true),
        ],
        "firstUnreadId": null,
        "unread": 0,
        "open": true,
        "toasts": [],
        "bursts": [
            { "id": "ami:🔥", "username": "Ami", "emoji": "🔥", "count": 7.0, "lastKey": "k7", "lane": 0.0 },
            { "id": "moi:😂", "username": "Knaoxtest", "emoji": "😂", "count": 3.0, "lastKey": "k3", "lane": 1.0 },
        ],
        "typing": { "key": "typingOne", "params": { "name": "Ami" } },
        "quickReactions": ["😂", "❤️", "🔥", "😮", "👍", "😭"],
        "held": 0,
    }))
    .ok()
}

struct DemoPage;

impl Render for DemoPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .p(px(32.0))
            .bg(theme::palette().surface_1)
            .text_color(theme::palette().text_primary)
            .child("Banc du chat de Watch Together — 😀 ❤️ 🎉 👍 🐙")
    }
}
