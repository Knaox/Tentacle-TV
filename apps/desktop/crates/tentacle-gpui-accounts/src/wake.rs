//! Le RÉVEIL de la fenêtre quand une vue a reçu ce qu'elle attendait. Relevé au banc (16/11, tête
//! `cc8b1188f`) : une page arrivée par navigation depuis une autre page de la coquille reçoit bien la
//! réponse du moteur (`cx.notify()`), mais la vue EN CACHE de la coquille n'est pas toujours
//! redessinée — l'attente restait à l'écran. D'ici la correction de la coquille
//! (`besoins/socle.md`), une vue qui attend réveille la fenêtre elle-même quand elle est servie.
use std::time::Duration;

use gpui::{Context, Task};

/// Surveille `loaded` (50 ms, dix secondes au plus) et redessine les fenêtres dès qu'il dit vrai.
pub fn wake_when<V: 'static>(cx: &mut Context<V>, loaded: impl Fn(&V) -> bool + 'static) -> Task<()> {
    cx.spawn(async move |view, cx| {
        // Née servie (sa réponse était gardée) : sa première image la montre, il n'y a personne à réveiller —
        // redessiner toute la fenêtre 50 ms plus tard tombait en plein fondu d'arrivée.
        if view.update(cx, |view, _| loaded(view)).unwrap_or(true) {
            return;
        }
        for _ in 0..200 {
            cx.background_executor().timer(Duration::from_millis(50)).await;
            let Ok(ready) = view.update(cx, |view, _| loaded(view)) else {
                return;
            };
            if ready {
                cx.update(|cx| cx.refresh_windows());
                return;
            }
        }
    })
}
