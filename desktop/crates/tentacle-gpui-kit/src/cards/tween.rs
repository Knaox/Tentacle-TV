//! Une TRANSITION interruptible — l'équivalent d'un `transition:` CSS : une valeur va vers sa
//! cible en une durée, sur une courbe ; changer de cible en cours de route repart de la valeur
//! COURANTE (jamais un saut). Au repos, rien n'est redemandé : la vue n'appelle
//! `window.request_animation_frame()` que tant que `is_running()`.
use std::time::{Duration, Instant};

/// Une valeur animée entre 0 et 1 (ou toute autre plage).
#[derive(Clone, Copy, Debug)]
pub struct Tween {
    from: f32,
    to: f32,
    started: Option<Instant>,
    duration: Duration,
}

impl Tween {
    /// Posée d'emblée à `value`, sans mouvement.
    pub fn at(value: f32) -> Self {
        Self {
            from: value,
            to: value,
            started: None,
            duration: Duration::ZERO,
        }
    }

    /// La cible courante.
    pub fn target(&self) -> f32 {
        self.to
    }

    /// Part vers `target` en `duration`, depuis la valeur COURANTE (lue par `ease`).
    pub fn go(&mut self, target: f32, duration: Duration, ease: impl Fn(f32) -> f32) {
        if (self.to - target).abs() < f32::EPSILON {
            return;
        }
        self.from = self.value(ease);
        self.to = target;
        self.duration = duration;
        self.started = (!duration.is_zero()).then(Instant::now);
    }

    /// Se pose sur `target` sans mouvement.
    pub fn snap(&mut self, target: f32) {
        *self = Self::at(target);
    }

    fn progress(&self) -> f32 {
        match self.started {
            Some(at) if !self.duration.is_zero() => {
                (at.elapsed().as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0)
            }
            _ => 1.0,
        }
    }

    /// La valeur à cet instant, sur la courbe donnée.
    pub fn value(&self, ease: impl Fn(f32) -> f32) -> f32 {
        let t = self.progress();
        if t >= 1.0 {
            return self.to;
        }
        self.from + (self.to - self.from) * ease(t)
    }

    /// Encore en route : la vue doit redemander une image.
    pub fn is_running(&self) -> bool {
        self.progress() < 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tween_at_rest_does_not_run() {
        let tween = Tween::at(0.0);
        assert!(!tween.is_running());
        assert_eq!(tween.value(|t| t), 0.0);
    }

    #[test]
    fn going_to_the_same_target_changes_nothing() {
        let mut tween = Tween::at(1.0);
        tween.go(1.0, Duration::from_millis(200), |t| t);
        assert!(!tween.is_running());
    }

    #[test]
    fn a_zero_duration_lands_at_once() {
        let mut tween = Tween::at(0.0);
        tween.go(1.0, Duration::ZERO, |t| t);
        assert!(!tween.is_running());
        assert_eq!(tween.value(|t| t), 1.0);
    }

    #[test]
    fn a_running_tween_starts_from_its_origin() {
        let mut tween = Tween::at(0.0);
        tween.go(1.0, Duration::from_secs(60), |t| t);
        assert!(tween.is_running());
        assert!(tween.value(|t| t) < 0.01);
        assert_eq!(tween.target(), 1.0);
    }
}
