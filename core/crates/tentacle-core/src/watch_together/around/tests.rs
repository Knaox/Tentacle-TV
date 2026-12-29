//! La soirée autour du film : le message reçu en passant, la ligne de l'accueil, les avis du groupe.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::notices::{News, Notices};
use super::pile::Pile;
use super::strip::{HomeStripKind, strip};
use crate::door::Event;
use crate::host::testing::TestHost;
use crate::text::said::Said;
use crate::watch_together::WatchTogetherEvent;
use crate::watch_together::affinity::view::AffinityPill;
use crate::watch_together::chat::view::ChatView;
use crate::watch_together::room_state::WtToastEffect;
use crate::watch_together::server::view::SessionView;

fn chat(toasts: &[(&str, &str)], bursts: &[(&str, f64, &str)]) -> ChatView {
    let toasts: Vec<Value> = toasts
        .iter()
        .map(|(id, who)| json!({ "id": id, "userId": who, "username": "Malo", "text": format!("mot {id}"), "at": 0 }))
        .collect();
    let bursts: Vec<Value> = bursts
        .iter()
        .map(|(key, count, who)| {
            json!({ "id": format!("{who}|emoji:🔥"), "username": "Malo", "emoji": "🔥", "count": count, "lastKey": key, "lane": 0 })
        })
        .collect();
    serde_json::from_value(json!({
        "groupId": "g", "rows": [], "firstUnreadId": null, "unread": 0, "open": false, "toasts": toasts,
        "bursts": bursts, "typing": null, "quickReactions": [],
    }))
    .expect("une vue du chat")
}

fn shown(pile: &Pile) -> Option<(&str, f64, u32)> {
    pile.note
        .as_ref()
        .map(|note| (note.key.as_str(), note.times, pile.under))
}

#[test]
fn a_message_shows_and_the_next_one_takes_its_place() {
    let mut pile = Pile::default();
    let mut hear = |chat: ChatView| {
        pile.hear(&chat, Some("moi"), true);
        shown(&pile).map(|(key, times, under)| (key.to_owned(), times, under))
    };
    assert_eq!(hear(chat(&[("1", "malo")], &[])), Some(("1".to_owned(), 1.0, 0)));
    // Le même état redit ne change rien.
    assert_eq!(hear(chat(&[("1", "malo")], &[])), Some(("1".to_owned(), 1.0, 0)));
    assert_eq!(
        hear(chat(&[("1", "malo"), ("2", "ines")], &[])),
        Some(("2".to_owned(), 1.0, 1))
    );
    // Une rafale est une nouvelle ; ce qui la prolonge ne compte pas dix messages.
    assert_eq!(
        hear(chat(&[("2", "ines")], &[("a", 1.0, "malo")])),
        Some(("a".to_owned(), 1.0, 2))
    );
    assert_eq!(
        hear(chat(&[("2", "ines")], &[("b", 4.0, "malo")])),
        Some(("b".to_owned(), 4.0, 2))
    );
}

#[test]
fn several_at_once_mine_never_and_what_was_kept_silent_does_not_come_back() {
    let mut pile = Pile::default();
    pile.hear(
        &chat(&[("1", "malo"), ("2", "malo"), ("3", "malo")], &[]),
        Some("moi"),
        true,
    );
    assert_eq!(shown(&pile), Some(("3", 1.0, 2)));
    pile.clear();
    pile.hear(&chat(&[("3", "malo")], &[]), Some("moi"), true);
    assert_eq!(shown(&pile), None);

    let mut mine = Pile::default();
    mine.hear(&chat(&[("1", "moi")], &[("a", 1.0, "moi")]), Some("moi"), true);
    assert_eq!(shown(&mine), None);

    let mut quiet = Pile::default();
    quiet.hear(&chat(&[("1", "malo")], &[]), Some("moi"), false);
    quiet.hear(&chat(&[("1", "malo")], &[]), Some("moi"), true);
    assert_eq!(shown(&quiet), None);
    quiet.hear(&chat(&[("1", "malo"), ("2", "malo")], &[]), Some("moi"), true);
    assert_eq!(shown(&quiet), Some(("2", 1.0, 0)));
}

#[test]
fn the_home_says_one_thing_the_most_important() {
    let mut session = SessionView::idle(None);
    let pill: AffinityPill =
        serde_json::from_value(json!({ "kind": "anime", "startedBy": "u", "sessionId": 1 })).unwrap();
    let kind = |session: &SessionView, pill: Option<&AffinityPill>, hidden: Option<&str>| {
        strip(session, pill, hidden).map(|line| (line.kind, line.dismissible))
    };
    assert_eq!(kind(&session, None, None), None);
    session.elsewhere = Some(
        serde_json::from_value(
            json!({ "groupId": "g", "hostUsername": "Zoé", "itemId": null, "memberCount": 1, "deviceCount": 1 }),
        )
        .unwrap(),
    );
    assert_eq!(kind(&session, None, None), Some((HomeStripKind::Elsewhere, true)));
    assert_eq!(kind(&session, None, Some("g")), None);
    session.is_in_group = true;
    assert_eq!(kind(&session, None, None), Some((HomeStripKind::Group, false)));
    session.live = true;
    assert_eq!(kind(&session, None, None), Some((HomeStripKind::Playing, false)));
    assert_eq!(kind(&session, Some(&pill), None), Some((HomeStripKind::Affinity, true)));
}

fn effect(key: &'static str) -> WtToastEffect {
    WtToastEffect {
        kind: "info",
        key,
        params: None,
        burst_key: None,
    }
}

#[test]
fn over_the_film_three_notices_and_never_the_same_twice() {
    let mut notices = Notices::default();
    for key in ["a", "a", "b", "c", "d"] {
        notices.make(News::of_room(&effect(key)), true);
    }
    let texts: Vec<Said> = notices.shown.iter().map(|notice| notice.text.clone()).collect();
    assert_eq!(
        texts,
        ["b", "c", "d"].map(|key| Said::key(format!("watchTogether:{key}")))
    );
}

#[test]
fn the_engine_times_the_message_and_the_notices_where_the_app_is() {
    let host = TestHost::with_server_session();
    let heard = Rc::new(RefCell::new(Vec::<Value>::new()));
    let sink = heard.clone();
    host.core().subscribe(move |json| {
        let event: Value = serde_json::from_str(json).unwrap();
        if event["type"] == "around" {
            sink.borrow_mut().push(event);
        }
    });
    let place = |notes: bool, watching: bool| {
        let place = json!({ "notes": notes, "watching": watching, "reader": false });
        host.ask(json!({ "domain": "watchTogether", "type": "aroundPlace", "place": place }));
        host.settle();
    };
    let say = |event: WatchTogetherEvent| host.context().events.emit(&Event::WatchTogether(event));
    let session = |key: &'static str| WatchTogetherEvent::Session {
        view: Box::new(SessionView {
            is_in_group: true,
            ..SessionView::idle(Some("moi".to_owned()))
        }),
        toasts: vec![effect(key)],
        follow: None,
        invite: None,
    };
    let last = || heard.borrow().last().cloned().expect("une vue");
    // Personne ne s'en sert (le bureau) : rien ne se dit.
    say(session("memberJoined"));
    assert!(heard.borrow().is_empty());

    place(true, false);
    say(session("memberJoined"));
    assert_eq!(last()["toasts"][0]["text"]["key"], "watchTogether:memberJoined");
    assert_eq!(last()["view"]["notices"], json!([]));
    say(WatchTogetherEvent::Chat {
        view: Box::new(chat(&[("1", "malo")], &[])),
    });
    assert_eq!(last()["view"]["note"]["text"], "mot 1");
    host.advance(6_100);
    assert_eq!(last()["view"]["note"], json!(null));

    place(false, true);
    say(session("memberLeft"));
    assert_eq!(
        (&last()["toasts"], &last()["view"]["notices"][0]["tone"]),
        (&json!([]), &json!("info"))
    );
    host.advance(3_600);
    assert_eq!(last()["view"]["notices"], json!([]));
}
