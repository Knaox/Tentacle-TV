//! La page de BANC du chat (`/dev/chat`, menu de débogage seulement — `TENTACLE_DEBUG_MENU`) : un chat
//! de groupe factice, sans serveur ni compte, pour VOIR ce que le chat dessine — emojis du fil, de la
//! saisie, du sélecteur, des rafales — dans un KWin virtuel (Linux n'a pas de `shot`). La vue est posée
//! sur le chat de l'app ; elle reste en passant à `/dev/lecture` (le chat par-dessus une mire qui joue).
//! Les envois partent au moteur, qui n'a pas de séance : « Doucement » est attendu.
use gpui::{App, AppContext as _, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use serde_json::json;
use tentacle_client::ChatView;
use tentacle_gpui_kit::debug::{DebugAction, DebugGroup};
use tentacle_gpui_kit::{debug, route, theme};

use super::{Chat, ChatHandle};

pub(super) const PATH: &str = "/dev/chat";

pub(super) fn install(cx: &mut App) {
    if !debug::wanted() {
        return;
    }
    route::register(cx, PATH, |_, _, _, cx| show(true, 0, cx));
    // La file du moteur retient trois envois (au-delà du débit) : la ligne d'état le dit.
    route::register(cx, "/dev/chat/file", |_, _, _, cx| show(true, 3, cx));
    // Le panneau fermé : la bulle, ses non-lus, l'aperçu d'un message reçu (refermer le panneau de la
    // page ouverte ne le montre pas : le moteur, sans séance, rend aussitôt sa vraie vue).
    route::register(cx, "/dev/chat/bulle", |_, _, _, cx| show(false, 0, cx));
    // Sans quitter la page : par-dessus une mire qui joue (`/dev/lecture`), où le moteur a déjà rendu sa
    // vraie vue (sans groupe) à l'ouverture de la lecture.
    debug::add_action(
        cx,
        DebugAction::button("wt-chat-demo", DebugGroup::App, "Chat de banc (Watch Together)", "w").run(|_, _, cx| {
            pose(true, 0, cx);
            "chat factice posé".into()
        }),
    );
}

fn pose(open: bool, held: u32, cx: &mut App) {
    if let (Some(view), Some(chat)) = (
        demo_view(open, held),
        cx.try_global::<ChatHandle>().map(|handle| handle.0.clone()),
    ) {
        chat.update(cx, |chat: &mut Chat, cx| {
            chat.view = Some(view);
            cx.notify();
        });
    }
}

fn show(open: bool, held: u32, cx: &mut App) -> gpui::AnyView {
    pose(open, held, cx);
    cx.new(|_| DemoPage).into()
}

/// Le fil d'un soir de séance : emojis seuls, emojis dans le texte, teintes, séquences ZWJ.
fn demo_view(open: bool, held: u32) -> Option<ChatView> {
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
        "unread": if open { 0 } else { 3 },
        "open": open,
        "toasts": if open { json!([]) } else {
            json!([{ "id": "5", "userId": "ami", "username": "Ami", "text": "Regarde ça 😱🍿 👀", "at": 1_765_000_000_000_u64 }])
        },
        "bursts": [
            { "id": "ami:🔥", "username": "Ami", "emoji": "🔥", "count": 7.0, "lastKey": "k7", "lane": 0.0 },
            { "id": "moi:😂", "username": "Knaoxtest", "emoji": "😂", "count": 3.0, "lastKey": "k3", "lane": 1.0 },
        ],
        "typing": { "key": "typingOne", "params": { "name": "Ami" } },
        "quickReactions": ["😂", "❤️", "🔥", "😮", "👍", "😭"],
        "held": held,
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
