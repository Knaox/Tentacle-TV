//! Linux : le PORTAIL d'inhibition (`org.freedesktop.portal.Inhibit`, par `ashpd` — la crate que
//! GPUI tire déjà). `Idle` tient l'écran (ni extinction, ni économiseur, ni verrouillage
//! d'inactivité), `Suspend` la mise en veille du système : les portails de KDE et de GNOME les
//! prennent tous les deux, sans dépendre d'un protocole Wayland que GNOME n'a pas
//! (`idle-inhibit`). Le garde de GPUI (`App::prevent_idle_sleep`) ne pose que `Suspend` : l'écran
//! s'éteindrait.
//!
//! Le portail est asynchrone (D-Bus) : un fil à nous, né à la première lecture, applique la
//! DERNIÈRE décision — jamais le fil de l'interface, qui n'attend rien. L'inhibition est une
//! requête du portail : on la ferme pour la rendre ; la session D-Bus fermée (sortie, plantage),
//! le portail la rend de lui-même.

use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

use ashpd::desktop::Request;
use ashpd::desktop::inhibit::{InhibitFlags, InhibitOptions, InhibitProxy};
use tentacle_core::playback::keep_awake::Hold;

use super::REASON;

#[derive(Default)]
pub struct Keeper {
    worker: Option<Sender<Hold>>,
}

impl Keeper {
    pub fn apply(&mut self, hold: Hold) {
        if self.worker.is_none() {
            if hold == Hold::Nothing {
                return;
            }
            let (tx, rx) = channel();
            match thread::Builder::new()
                .name("keep-awake".into())
                .spawn(move || work(&rx))
            {
                Ok(_) => self.worker = Some(tx),
                Err(error) => return eprintln!("[veille] fil du portail refusé : {error}"),
            }
        }
        if let Some(worker) = &self.worker {
            let _ = worker.send(hold);
        }
    }
}

/// Le fil : la dernière décision reçue remplace l'inhibition tenue.
fn work(decisions: &Receiver<Hold>) {
    let mut held: Option<Request<()>> = None;
    while let Ok(mut hold) = decisions.recv() {
        while let Ok(newer) = decisions.try_recv() {
            hold = newer;
        }
        if let Some(request) = held.take()
            && let Err(error) = block_on(request.close())
        {
            eprintln!("[veille] inhibition non rendue : {error}");
        }
        if hold != Hold::Nothing {
            match block_on(inhibit(hold)) {
                Ok(request) => held = Some(request),
                Err(error) => eprintln!("[veille] portail d'inhibition indisponible : {error}"),
            }
        }
    }
}

async fn inhibit(hold: Hold) -> ashpd::Result<Request<()>> {
    let flags = match hold {
        Hold::Display => InhibitFlags::Suspend | InhibitFlags::Idle,
        Hold::System | Hold::Nothing => InhibitFlags::Suspend.into(),
    };
    let proxy = InhibitProxy::new().await?;
    let request = proxy
        .inhibit(None, flags, InhibitOptions::default().set_reason(REASON))
        .await?;
    request.response()?;
    Ok(request)
}

/// Attend un futur sur CE fil : `zbus` a ses propres fils d'entrées-sorties, il suffit de dormir
/// jusqu'au réveil.
fn block_on<F: Future>(future: F) -> F::Output {
    struct Unpark(Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Unpark(thread::current())));
    let mut context = Context::from_waker(&waker);
    let mut future = pin!(future);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}
