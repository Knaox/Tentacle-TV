//! Le chat : le réducteur porté (les cas de `chatState.test.ts`), puis le canal par la porte.

use serde_json::{Value, json};

use super::state::{ChatState, FloatingReaction};
use crate::host::testing::TestHost;
use crate::watch_together::model::WtChatMessage;

fn message(id: &str, user: &str) -> WtChatMessage {
    WtChatMessage {
        id: id.to_owned(),
        user_id: user.to_owned(),
        username: format!("nom-{user}"),
        text: "salut".to_owned(),
        at: 1.0,
        from: None,
        header: None,
    }
}

fn reaction(key: &str, user: &str, emoji: &str, added_at: f64) -> FloatingReaction {
    FloatingReaction {
        key: key.to_owned(),
        user_id: user.to_owned(),
        username: user.to_owned(),
        emoji: Some(emoji.to_owned()),
        gif: None,
        count: None,
        added_at: Some(added_at),
    }
}

#[test]
fn a_closed_panel_counts_and_previews_others_messages_only_once() {
    let mut chat = ChatState::default();
    assert!(chat.message(message("m1", "a"), false));
    assert!(!chat.message(message("m1", "a"), false), "déjà connu");
    chat.message(message("m2", "moi"), true);
    assert_eq!((chat.unread, chat.toasts.len(), chat.messages.len()), (1, 1, 2));
    for index in 0..6 {
        chat.message(message(&format!("x{index}"), "b"), false);
    }
    assert_eq!(chat.toasts.len(), super::state::WT_CHAT_TOAST_MAX);
    chat.set_open(true, Some("moi"));
    assert_eq!((chat.unread, chat.toasts.len()), (0, 0));
}

#[test]
fn a_burst_of_the_same_reaction_is_one_counted_bubble() {
    let mut chat = ChatState::default();
    chat.add_reaction(reaction("k1", "a", "🔥", 0.0));
    chat.add_reaction(reaction("k2", "a", "🔥", 500.0));
    chat.add_reaction(reaction("k3", "b", "🔥", 600.0));
    assert_eq!(chat.reactions.len(), 2);
    assert_eq!(chat.reactions[0].count, Some(2.0));
    assert_eq!(chat.reactions[0].key, "k2");
    // Trop tard : une bulle de plus.
    chat.add_reaction(reaction("k4", "a", "🔥", 5_000.0));
    assert_eq!(chat.reactions.len(), 3);
}

#[test]
fn typing_expires_and_a_sent_message_ends_it() {
    let mut chat = ChatState::default();
    chat.typing("a", "Alice", true, 0.0);
    chat.typing("b", "Bob", true, 1_000.0);
    chat.message(message("m1", "a"), false);
    assert_eq!(chat.typing.len(), 1);
    assert!(chat.prune_typing(10_000.0));
    assert!(chat.typing.is_empty());
}

#[test]
fn history_replaces_the_thread_even_when_empty() {
    let mut chat = ChatState::default();
    chat.message(message("m1", "a"), false);
    chat.history("g2".to_owned(), Vec::new());
    assert!(chat.messages.is_empty());
    assert_eq!(chat.group_id.as_deref(), Some("g2"));
}

#[test]
fn without_a_session_held_by_the_core_nothing_is_sent() {
    let host = TestHost::with_server_session();
    let reply = host.ask(json!({ "domain": "watchTogether", "type": "chatSend", "text": "  bonjour " }));
    assert_eq!(reply["data"], Value::Bool(false), "{reply}");
    let view = host.ask(json!({ "domain": "watchTogether", "type": "chatView" }));
    assert_eq!(view["data"]["rows"], json!([]));
    assert!(view["data"]["typing"].is_null());
}

#[test]
fn the_sender_sees_its_own_reactions_and_gifs_with_the_panel_open() {
    // L-5 (04/12) : on réagit depuis le panneau OUVERT ; l'écho du serveur (`sendToRoom` : tous les
    // appareils liés, le sien compris) doit faire une bulle chez l'expéditeur comme chez les autres.
    use crate::watch_together::messages::WtServerMessage;
    let host = TestHost::with_server_session();
    let context = host.context();
    let me = context.session.user_id().unwrap_or_default();
    super::runtime::set_open(&context, true);
    let echo = |value: Value| super::runtime::receive(&context, &WtServerMessage::parse(&value), &me);
    assert!(echo(
        json!({ "type": "wt:reaction", "userId": me, "username": "Moi", "emoji": "🔥", "at": 1.0 })
    ));
    assert!(echo(json!({ "type": "wt:gif", "userId": me, "username": "Moi",
        "url": "https://static.klipy.com/x.gif", "w": 220.0, "h": 124.0, "at": 2.0 })));
    let view = super::view::chat_view(&context);
    assert!(view.open);
    assert_eq!(view.bursts.len(), 2, "{:?}", view.bursts);
    assert_eq!(view.bursts[0].emoji.as_deref(), Some("🔥"));
    assert_eq!(
        view.bursts[1].gif.as_ref().map(|gif| gif.url.as_str()),
        Some("https://static.klipy.com/x.gif")
    );
    assert!(view.toasts.is_empty(), "aucun aperçu panneau ouvert");
}
