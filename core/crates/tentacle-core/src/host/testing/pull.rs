//! Un tireur de doublure : il note ce qu'on lui demande, et le test dit ce qui arrive et comment ça finit.
//! Une pause ou une annulation s'entend, comme chez le vrai.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::task::{Poll, Waker};

use async_trait::async_trait;

use crate::host::{MediaPuller, PullEnd, PullNews, PullRequest, PullSwitch};

#[derive(Default)]
struct Flight {
    news: RefCell<Vec<PullNews>>,
    end: RefCell<Option<PullEnd>>,
    waker: RefCell<Option<Waker>>,
    bytes: Cell<i64>,
}

impl Flight {
    fn wake(&self) {
        if let Some(waker) = self.waker.borrow_mut().take() {
            waker.wake();
        }
    }
}

#[derive(Default)]
pub struct FakePuller {
    asked: RefCell<Vec<PullRequest>>,
    flights: RefCell<Vec<Rc<Flight>>>,
    /// Le tirage arrêté garde son fichier tant que le test ne le lâche pas.
    pub holds_on: Cell<bool>,
}

impl FakePuller {
    /// Les demandes reçues depuis le début.
    pub fn asked(&self) -> Vec<PullRequest> {
        self.asked.borrow().clone()
    }

    fn flight(&self, index: usize) -> Rc<Flight> {
        self.flights.borrow()[index].clone()
    }

    /// Le tirage `index` a écrit `bytes` octets en tout.
    pub fn bytes(&self, index: usize, bytes: i64) {
        let flight = self.flight(index);
        flight.bytes.set(bytes);
        flight.news.borrow_mut().push(PullNews::Bytes(bytes));
        flight.wake();
    }

    pub fn finish(&self, index: usize, end: PullEnd) {
        let flight = self.flight(index);
        *flight.end.borrow_mut() = Some(end);
        flight.wake();
    }
}

#[async_trait(?Send)]
impl MediaPuller for FakePuller {
    async fn pull(&self, request: PullRequest, switch: PullSwitch, news: &dyn Fn(PullNews)) -> PullEnd {
        let flight = Rc::new(Flight::default());
        flight.bytes.set(request.resume_from);
        self.asked.borrow_mut().push(request);
        self.flights.borrow_mut().push(flight.clone());
        if !self.holds_on.get() {
            let stopped = flight.clone();
            switch.follow(move |asked| {
                let end = if asked.cancel {
                    PullEnd::Canceled
                } else if asked.pause {
                    PullEnd::Paused {
                        bytes: stopped.bytes.get(),
                    }
                } else {
                    return;
                };
                *stopped.end.borrow_mut() = Some(end);
                stopped.wake();
            });
        }
        std::future::poll_fn(|cx| {
            for said in std::mem::take(&mut *flight.news.borrow_mut()) {
                news(said);
            }
            match flight.end.borrow_mut().take() {
                Some(end) => Poll::Ready(end),
                None => {
                    *flight.waker.borrow_mut() = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        })
        .await
    }
}
