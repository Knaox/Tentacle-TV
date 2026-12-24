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
    route::register(cx, "/dev/chat/pire", |_, _, _, cx| show_with(true, 0, Fil::Pire, cx));
    route::register(cx, "/dev/chat/vide", |_, _, _, cx| show_with(true, 0, Fil::Vide, cx));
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

/// Le fil posé : une soirée ordinaire, le pire de ce qu'on peut y écrire, ou rien encore.
#[derive(Clone, Copy, PartialEq)]
enum Fil {
    Soir,
    Pire,
    Vide,
}

fn pose(open: bool, held: u32, cx: &mut App) {
    pose_with(open, held, Fil::Soir, cx);
}

fn pose_with(open: bool, held: u32, fil: Fil, cx: &mut App) {
    if let (Some(view), Some(chat)) = (
        demo_view(open, held, fil),
        cx.try_global::<ChatHandle>().map(|handle| handle.0.clone()),
    ) {
        chat.update(cx, |chat: &mut Chat, cx| {
            chat.moments = Default::default();
            chat.thread_opens();
            chat.take(Some(view), cx);
        });
    }
}

fn show(open: bool, held: u32, cx: &mut App) -> gpui::AnyView {
    show_with(open, held, Fil::Soir, cx)
}

fn show_with(open: bool, held: u32, fil: Fil, cx: &mut App) -> gpui::AnyView {
    pose_with(open, held, fil, cx);
    cx.new(|_| DemoPage).into()
}

/// Ce qui se dit : (membre, texte, minutes depuis le début, emojis seuls).
const SOIR: &[(&str, &str, u64, bool)] = &[
    ("Malo", "J'ai le pop-corn 🍿", 0, false),
    ("Malo", "C'est celui avec les champignons ?", 0, false),
    ("moi", "Oui, et ils ne sont pas contents", 1, false),
    ("Inès", "😂😂", 1, true),
    ("moi", "On lance quand Théo arrive", 14, false),
    ("moi", "Deux minutes", 14, false),
    (
        "Théo",
        "Me voilà, désolé, le métro était arrêté entre deux stations",
        16,
        false,
    ),
];
const PIRE: &[(&str, &str, u64, bool)] = &[
    (
        "Aleksandra Wiśniewska-Kowalczyk",
        "https://jellyfin.exemple.org/web/index.html#!/details?id=1b11542c6c605dc93592c2b1bd21ac22&serverId=22f44bda",
        0,
        false,
    ),
    ("Jo", "k", 0, false),
    (
        "Jo",
        "Anticonstitutionnellement-hippopotomonstrosesquippedaliophobie",
        0,
        false,
    ),
    ("美咲", "このシーン、最高だった。もう一回見たい！", 3, false),
    ("سلمى", "المشهد ده أحلى حاجة في الفيلم", 3, false),
    (
        "moi",
        "Alors là je ne suis pas d'accord : la fin du premier était bien plus belle, plus lente, et on y croyait \
         vraiment, alors qu'ici tout va trop vite et personne n'a le temps d'avoir peur pour eux avant que ça explose.",
        25,
        false,
    ),
    ("moi", "👨‍👩‍👧🇫🇷👍🏽", 25, true),
];

fn demo_view(open: bool, held: u32, fil: Fil) -> Option<ChatView> {
    let said = match fil {
        Fil::Soir => SOIR,
        Fil::Pire => PIRE,
        Fil::Vide => &[],
    };
    let rows: Vec<_> = said
        .iter()
        .enumerate()
        .map(|(rank, (who, text, minutes, emoji_only))| {
            json!({
                "message": { "id": format!("m{rank}"), "userId": who, "username": who, "text": text,
                    "at": 1_765_000_000_000_u64 + minutes * 60_000 },
                "isSelf": *who == "moi", "isAdmin": false, "first": false, "last": false, "emojiOnly": emoji_only,
            })
        })
        .collect();
    let gif = super::super::bubbles::demo::sample_url();
    let bursts = if fil == Fil::Vide {
        json!([])
    } else {
        json!([
            { "id": "Inès|gif:banc", "username": "Inès", "gif": { "url": gif, "w": 220.0, "h": 150.0 }, "count": 1.0,
              "lastKey": "g1", "lane": 0.0 },
            { "id": "Malo|emoji:🔥", "username": "Malo", "emoji": "🔥", "count": 7.0, "lastKey": "k7", "lane": 0.0 },
            { "id": "Malo|emoji:😮", "username": "Malo", "emoji": "😮", "count": 1.0, "lastKey": "k8", "lane": 0.0 },
        ])
    };
    let typing = if fil == Fil::Vide {
        json!(null)
    } else {
        json!({ "key": "typingOne", "params": { "name": "Malo" } })
    };
    serde_json::from_value(json!({
        "groupId": "banc",
        "rows": rows,
        "firstUnreadId": null,
        "unread": if open { 0 } else { 3 },
        "open": open,
        "toasts": [],
        "bursts": bursts,
        "typing": typing,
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
