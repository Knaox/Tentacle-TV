use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use super::Coalescer;
use crate::host::testing::TestHost;
use crate::host::{HttpRequest, HttpResponse, TransportError};
use crate::library::remote::fetch::join_all;

type Answer = Result<HttpResponse, TransportError>;

/// Un « réseau » qui répond après `delay` ms (temps simulé) et compte ce qui part.
fn network(
    host: &TestHost,
    sent: &Rc<Cell<u32>>,
    delay: u64,
) -> impl Fn(HttpRequest) -> Pin<Box<dyn Future<Output = Answer>>> {
    let timers = host.context().timers.clone();
    let sent = sent.clone();
    move |request: HttpRequest| {
        sent.set(sent.get() + 1);
        let timers = timers.clone();
        Box::pin(async move {
            timers.wait(delay).await;
            Ok(HttpResponse {
                status: 200,
                headers: Vec::new(),
                body: request.url.into_bytes(),
            })
        })
    }
}

#[test]
fn deux_lectures_identiques_en_vol_ne_font_partir_qu_une_requete() {
    let host = TestHost::new();
    let coalescer = Coalescer::default();
    let sent = Rc::new(Cell::new(0));
    let send = network(&host, &sent, 50);
    let read = |url: &str| coalescer.send(HttpRequest::get(url).header("Authorization", "a"), &send);
    let answers = host.block_on(join_all(vec![
        Box::pin(read("http://s.test/Views")) as Pin<Box<dyn Future<Output = Answer>>>,
        Box::pin(read("http://s.test/Views")),
        Box::pin(read("http://s.test/Resume")),
    ]));
    assert_eq!(sent.get(), 2, "Views une fois, Resume une fois");
    assert_eq!(
        answers[0].as_ref().map(|r| r.body.clone()),
        answers[1].as_ref().map(|r| r.body.clone())
    );
    assert_eq!(coalescer.in_flight(), 0, "rien n'est gardé une fois la réponse rendue");
    // La réponse rendue, la lecture suivante repart.
    host.block_on(read("http://s.test/Views")).expect("réponse");
    assert_eq!(sent.get(), 3);
}

#[test]
fn des_en_tetes_differents_ou_une_ecriture_entre_deux_font_deux_requetes() {
    let host = TestHost::new();
    let coalescer = Coalescer::default();
    let sent = Rc::new(Cell::new(0));
    let send = network(&host, &sent, 50);
    let as_user = |token: &str| {
        coalescer.send(
            HttpRequest::get("http://s.test/Views").header("Authorization", token),
            &send,
        )
    };
    host.block_on(join_all(vec![
        Box::pin(as_user("a")) as Pin<Box<dyn Future<Output = Answer>>>,
        Box::pin(as_user("b")),
    ]));
    assert_eq!(sent.get(), 2, "deux comptes : deux requêtes");

    // Une lecture part, puis une écriture, puis la même lecture : celle-ci repart (état d'après).
    sent.set(0);
    let timers = host.context().timers.clone();
    let late_read = async {
        timers.wait(10).await;
        coalescer
            .send(HttpRequest::post("http://s.test/Users/Me/FavoriteItems/x"), &send)
            .await
            .expect("écriture");
        as_user("a").await
    };
    host.block_on(join_all(vec![
        Box::pin(as_user("a")) as Pin<Box<dyn Future<Output = Answer>>>,
        Box::pin(late_read),
    ]));
    assert_eq!(sent.get(), 3, "lecture, écriture, puis une NOUVELLE lecture");
}

#[test]
fn la_premiere_lecture_abandonnee_laisse_partir_celles_qui_l_attendaient() {
    let host = TestHost::new();
    let coalescer = Coalescer::default();
    let sent = Rc::new(Cell::new(0));
    let send = network(&host, &sent, 50);
    let timers = host.context().timers.clone();
    let read = || coalescer.send(HttpRequest::get("http://s.test/Views"), &send);
    // La première est abandonnée à 20 ms (sa vue a disparu) ; la seconde, partie à 10 ms, l'attendait.
    let abandoned = async {
        let first = read();
        let stop = timers.wait(20);
        futures_first(first, stop).await;
        None
    };
    let follower = async {
        timers.wait(10).await;
        Some(read().await)
    };
    let answers = host.block_on(join_all(vec![
        Box::pin(abandoned) as Pin<Box<dyn Future<Output = Option<Answer>>>>,
        Box::pin(follower),
    ]));
    assert!(matches!(answers[1], Some(Ok(_))), "la seconde a sa réponse");
    assert_eq!(sent.get(), 2, "la seconde est repartie seule");
    assert_eq!(coalescer.in_flight(), 0);
}

/// Mène `work` jusqu'à ce que `stop` arrive, puis l'abandonne (le laisse tomber).
async fn futures_first<A, B>(work: impl Future<Output = A>, stop: impl Future<Output = B>) {
    let mut work = std::pin::pin!(work);
    let mut stop = std::pin::pin!(stop);
    std::future::poll_fn(move |cx| {
        if stop.as_mut().poll(cx).is_ready() {
            return std::task::Poll::Ready(());
        }
        let _ = work.as_mut().poll(cx);
        std::task::Poll::Pending
    })
    .await;
}
