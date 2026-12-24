//! Une réponse demandée pour un compte, arrivée quand un autre a pris la place : ni montrée, ni gardée.
use gpui::{AppContext, Context, Task, TestAppContext};
use smol::channel::{Sender, bounded};

use super::super::cache::{self, QueryKey};
use super::super::resource::spawn;
use super::super::{Loadable, Resource};
use super::*;

struct Page {
    name: Resource<String>,
    _task: Option<Task<()>>,
}

/// Une page dont la réponse est en vol, et de quoi la faire arriver.
fn waiting(cx: &mut TestAppContext, key: &QueryKey) -> (gpui::Entity<Page>, Sender<String>) {
    let (send, receive) = bounded::<String>(1);
    let key = key.clone();
    let page = cx.new(|cx: &mut Context<Page>| {
        let flight = fly(cx, &key, move || async move { Ok(receive.recv().await.unwrap()) });
        Page {
            name: Resource::idle(),
            _task: Some(spawn(cx, |page: &mut Page| &mut page.name, flight, true)),
        }
    });
    cx.run_until_parked();
    (page, send)
}

fn shown(page: &gpui::Entity<Page>, cx: &mut TestAppContext) -> Option<String> {
    page.read_with(cx, |page, _| match page.name.state() {
        Loadable::Ready(value) => Some(value.clone()),
        _ => None,
    })
}

#[gpui::test]
fn the_answer_of_the_account_before_is_neither_shown_nor_kept(cx: &mut TestAppContext) {
    let key = QueryKey::new("tests.other_account", &());
    let (page, send) = waiting(cx, &key);
    // L'autre profil s'ouvre pendant que la réponse du premier vole encore.
    cx.update(|cx| {
        cache::change_owner();
        cache::invalidate_all(cx);
    });
    send.try_send("les reprises d'avant".into()).unwrap();
    cx.run_until_parked();
    assert_eq!(shown(&page, cx), None, "elle ne se montre pas chez l'autre");
    assert_eq!(cache::recall::<String>(&key), None, "elle ne s'y range pas non plus");
    // La demande du nouveau compte, elle, repart : elle ne rejoint pas celle d'avant.
    let (page, send) = waiting(cx, &key);
    send.try_send("les siennes".into()).unwrap();
    cx.run_until_parked();
    assert_eq!(shown(&page, cx).as_deref(), Some("les siennes"));
    assert_eq!(cache::recall::<String>(&key).as_deref(), Some("les siennes"));
}

#[gpui::test]
fn an_answer_a_gesture_made_wrong_is_shown_but_not_kept(cx: &mut TestAppContext) {
    let key = QueryKey::new("tests.gesture", &());
    let (page, send) = waiting(cx, &key);
    cx.update(|cx| cache::invalidate(cx, &key));
    send.try_send("d'avant le geste".into()).unwrap();
    cx.run_until_parked();
    assert_eq!(shown(&page, cx).as_deref(), Some("d'avant le geste"));
    assert_eq!(cache::recall::<String>(&key), None);
}
