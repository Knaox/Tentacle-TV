//! L'ARRIVÉE d'Octave, prise en main (F-8, vague 4F) — `page::claim_arrival`. Sans elle, la coquille de l'app
//! juge seule : Octave ne serait complète qu'avec ses données PUIS ses pochettes. Elle se voit dès l'image du clic
//! (`shell/src/settle.rs`), et ses pochettes arrivent dedans, en fondu.
//!
//! La règle : Octave se dit complète dès que ses PREMIÈRES demandes ont répondu — tout de suite si la préparation au
//! repos (`prepare.rs`) ou une visite d'avant les a déjà — et, sinon, après `WAIT` au plus. Jamais d'attente des
//! pochettes, ni de barre d'attente au-dessus d'une coquille déjà utilisable.

use std::time::{Duration, Instant};

use gpui::{App, Context};
use tentacle_gpui_kit::{activity, page};

/// Le plus long qu'Octave se dise en route.
const WAIT: Duration = Duration::from_millis(200);
const STEP: Duration = Duration::from_millis(8);

pub struct Arrival {
    claim: page::ArrivalClaim,
    born: Instant,
}

/// Dans le constructeur de la page, AVANT ses demandes.
pub fn claim(cx: &mut App) -> Arrival {
    Arrival {
        claim: page::claim_arrival(cx),
        born: Instant::now(),
    }
}

impl Arrival {
    /// Après les demandes de la page : prête tout de suite si rien n'attend, sinon dès que tout a répondu.
    pub fn follow<V: 'static>(self, cx: &mut Context<V>) {
        let ready = page::Arrival {
            ready: true,
            instant: false,
        };
        if activity::page_first_loads() == 0 {
            self.claim.report(ready, cx);
            return;
        }
        cx.spawn(async move |_, cx| {
            while activity::page_first_loads() > 0 && self.born.elapsed() < WAIT {
                cx.background_executor().timer(STEP).await;
            }
            cx.update(|cx| self.claim.report(ready, cx));
        })
        .detach();
    }
}
