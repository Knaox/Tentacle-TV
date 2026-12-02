//! Le GEL du fil de l'interface : un battement toutes les 16 ms qui redemande une image (une page
//! qui s'anime), et le plus long écart entre deux battements. Un fil bloqué — la naissance du cœur
//! de mpv, un pilote qui tient son verrou pendant que mpv crée son périphérique Vulkan, une image
//! qui ne se présente pas — l'allonge d'autant : c'est le « micro-gel » au lancement d'une lecture.
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{AsyncApp, WindowHandle};

use crate::stage::BenchStage;

#[derive(Default)]
pub struct Stalls {
    last: Option<Instant>,
    worst: Duration,
}

pub type Probe = Rc<RefCell<Stalls>>;

/// Le battement, jusqu'à la fermeture de la fenêtre.
pub fn start(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) -> Probe {
    let probe = Probe::default();
    let beat = probe.clone();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(Duration::from_millis(16)).await;
            let now = Instant::now();
            {
                let mut stalls = beat.borrow_mut();
                if let Some(last) = stalls.last {
                    stalls.worst = stalls.worst.max(now - last);
                }
                stalls.last = Some(now);
            }
            if handle.update(cx, |_, window, _| window.refresh()).is_err() {
                break;
            }
        }
    })
    .detach();
    probe
}

/// Le pire écart depuis le relevé précédent (en ms), remis à zéro.
pub fn take_worst_ms(probe: &Probe) -> f64 {
    std::mem::take(&mut probe.borrow_mut().worst).as_secs_f64() * 1000.0
}
