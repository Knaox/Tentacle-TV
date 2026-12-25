//! LE FONDU D'UNE IMAGE QUI ARRIVE : 220 ms, `ease-out`. L'opacité se lit dans la scène (`motion::timed`) : sa carte se
//! dessine une fois au départ, une fois à l'arrivée, et la page qui la porte continue de se rejouer.
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, EntityId, SceneMove, Window};

use crate::motion::timed;
use crate::theme;

fn opacity(after: Duration) -> f32 {
    let t = after.as_secs_f32() / theme::DURATION_CARD.as_secs_f32();
    (theme::ease_out_css())(t.min(1.0))
}

/// L'opacité d'une image prête depuis `since` ; `None` : elle est arrivée.
pub(super) fn at(since: Instant) -> Option<f32> {
    let after = since.elapsed();
    (after < theme::DURATION_CARD).then(|| opacity(after))
}

/// L'image prête depuis `since`, dans la boîte de cet état, se fond d'elle-même. Rend la clé qui la porte (`mover`).
pub(super) fn play(state: EntityId, since: Instant, window: &mut Window, cx: &mut App) -> u64 {
    let mut hasher = DefaultHasher::new();
    ("image.fade", state).hash(&mut hasher);
    let key = hasher.finish();
    let pose = |after| SceneMove {
        opacity: opacity(after),
        ..SceneMove::default()
    };
    timed::play(key, since, theme::DURATION_CARD, vec![(key, Rc::new(pose))], window, cx);
    key
}
