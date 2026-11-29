//! L'ENTRÉE d'une rangée — `rowEntrance.ts` et `useRowEntrance.ts` de la référence, à la lettre :
//! le titre se pose (8 points, 220 ms), les cartes de la PREMIÈRE vue montent (10 points, 260 ms)
//! en cascade sur 110 ms au plus, courbe `--ease-out` ; l'opacité est pleine à mi-course. Des
//! rangées qui entrent ensemble (ouverture de page) se suivent de 60 ms (180 au plus) ; une rangée
//! qui entre seule part tout de suite. Une rangée revenue avec le MÊME contenu ne la rejoue pas.
//!
//! GPUI n'a pas de `transform` : la montée est un décalage RELATIF (la place reste prise, rien ne
//! bouge autour) ; rien ne tourne une fois la rangée posée.
use std::collections::HashSet;
use std::time::{Duration, Instant};

use gpui::{Animation, AnimationElement, AnimationExt, App, ElementId, Global, IntoElement, Styled, px};

use crate::theme;

/// `CARD_ENTER_MS`, `HEADER_ENTER_MS`.
pub const CARD_ENTER: Duration = Duration::from_millis(260);
pub const HEADER_ENTER: Duration = Duration::from_millis(220);
/// `CARD_STEP_MS`, `CARD_SPREAD_MS`.
pub const CARD_STEP_MS: f32 = 30.0;
pub const CARD_SPREAD_MS: f32 = 110.0;
/// `ROW_BATCH_WINDOW_MS`, `ROW_STEP_MS`, `ROW_MAX_DELAY_MS`.
pub const ROW_BATCH_WINDOW: Duration = Duration::from_millis(120);
pub const ROW_STEP_MS: f32 = 60.0;
pub const ROW_MAX_DELAY_MS: f32 = 180.0;
/// `CARD_FROM`, `HEADER_FROM` : la course de départ, en points.
pub const CARD_FROM: f32 = 10.0;
pub const HEADER_FROM: f32 = 8.0;

/// Le retard de chaque carte visible, dans l'ordre de la piste (`cardEntranceDelays`).
pub fn card_delays(count: usize) -> Vec<f32> {
    match count {
        0 => Vec::new(),
        1 => vec![0.0],
        _ => {
            let step = CARD_STEP_MS.min(CARD_SPREAD_MS / (count - 1) as f32);
            (0..count).map(|index| (index as f32 * step).round()).collect()
        }
    }
}

/// Où en est un élément qui entre : `p` l'avancée de SA courbe (0 → 1, déjà passée par la courbe).
/// L'opacité est pleine à mi-course (`entranceKeyframes`), la course va jusqu'au bout.
pub fn entrance_frame(eased: f32, from: f32) -> (f32, f32) {
    let eased = eased.clamp(0.0, 1.0);
    ((eased / 0.5).min(1.0), from * (1.0 - eased))
}

/// L'horloge des lots et la mémoire des entrées jouées, une pour l'app.
#[derive(Default)]
pub struct EntranceClock {
    last_start: Option<Instant>,
    last_delay: f32,
    played: HashSet<String>,
}

impl Global for EntranceClock {}

impl EntranceClock {
    /// Le retard de départ d'une rangée qui entre à `now` (`createEntranceClock().slot`).
    pub fn slot(&mut self, now: Instant) -> f32 {
        let batched = self
            .last_start
            .is_some_and(|last| now.saturating_duration_since(last) < ROW_BATCH_WINDOW);
        let delay = if batched {
            (self.last_delay + ROW_STEP_MS).min(ROW_MAX_DELAY_MS)
        } else {
            0.0
        };
        self.last_start = Some(now);
        self.last_delay = delay;
        delay
    }
}

/// Une rangée qui entre : son retard de lot, ou `None` si ce contenu est déjà entré une fois
/// (`rowEntranceMemory`) — elle se pose sans mouvement.
pub fn row_slot(content: &str, cx: &mut App) -> Option<f32> {
    let clock = cx.default_global::<EntranceClock>();
    if !clock.played.insert(content.to_owned()) {
        return None;
    }
    Some(clock.slot(Instant::now()))
}

/// Joue l'entrée d'un élément : il attend `delay` (invisible, sa place prise), puis monte de
/// `from` points en `duration` sur `--ease-out`. `id` : l'entrée se joue UNE fois par identifiant.
pub fn enter<E: IntoElement + Styled + 'static>(
    id: impl Into<ElementId>,
    element: E,
    delay_ms: f32,
    duration: Duration,
    from: f32,
) -> AnimationElement<E> {
    let total = Duration::from_secs_f32(delay_ms.max(0.0) / 1000.0) + duration;
    let delay_share = delay_ms.max(0.0) / 1000.0 / total.as_secs_f32();
    let ease = theme::ease_out();
    element.with_animation(id, Animation::new(total), move |element, t| {
        let own = ((t - delay_share) / (1.0 - delay_share)).clamp(0.0, 1.0);
        let (opacity, offset) = entrance_frame(ease(own), from);
        element.opacity(opacity).relative().top(px(offset))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_posters_spread_over_110_ms() {
        let delays = card_delays(7);
        assert_eq!(delays.first(), Some(&0.0));
        assert_eq!(delays.last(), Some(&110.0));
        assert_eq!(card_delays(3), vec![0.0, 30.0, 60.0]);
        assert!(card_delays(0).is_empty());
    }

    #[test]
    fn opacity_is_full_at_half_the_curve_and_the_rise_ends_at_rest() {
        assert_eq!(entrance_frame(0.0, 10.0), (0.0, 10.0));
        assert_eq!(entrance_frame(0.5, 10.0), (1.0, 5.0));
        assert_eq!(entrance_frame(1.0, 10.0), (1.0, 0.0));
    }

    #[test]
    fn rows_entering_together_follow_each_other_a_lone_row_leaves_at_once() {
        let mut clock = EntranceClock::default();
        let start = Instant::now();
        assert_eq!(clock.slot(start), 0.0);
        assert_eq!(clock.slot(start + Duration::from_millis(10)), 60.0);
        assert_eq!(clock.slot(start + Duration::from_millis(20)), 120.0);
        assert_eq!(clock.slot(start + Duration::from_millis(30)), 180.0);
        assert_eq!(clock.slot(start + Duration::from_millis(40)), 180.0);
        assert_eq!(clock.slot(start + Duration::from_secs(2)), 0.0);
    }
}
