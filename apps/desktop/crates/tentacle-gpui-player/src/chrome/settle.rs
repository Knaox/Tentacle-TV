//! Le RESSORT « posé » du verre (`--lg-spring-settle-easing`, `theme/glass/physics.css`) : un
//! `linear()` de 41 points, la courbe du rail qui s'épaissit et de la poignée qui paraît
//! (`--lg-player-settle-ms`, 275 ms). Le kit (`motion`) n'en a pas : la courbe se passe à
//! `motion::transition` comme toute autre.

/// Les 41 points de `--lg-spring-settle-easing`.
const SETTLE: [f32; 41] = [
    0.0, 0.0124, 0.0444, 0.0897, 0.1436, 0.2023, 0.2631, 0.324, 0.3835, 0.4406, 0.4947, 0.5453, 0.5923, 0.6355, 0.6751,
    0.7111, 0.7437, 0.773, 0.7994, 0.8231, 0.8442, 0.8629, 0.8796, 0.8944, 0.9075, 0.919, 0.9292, 0.9382, 0.9461,
    0.953, 0.959, 0.9643, 0.969, 0.973, 0.9766, 0.9797, 0.9824, 0.9847, 0.9867, 0.9885, 1.0,
];

/// La courbe, à passer à `motion::transition` (`linear()` : segments droits entre les points).
pub fn settle() -> impl Fn(f32) -> f32 + Clone {
    |t: f32| {
        let at = t.clamp(0.0, 1.0) * (SETTLE.len() - 1) as f32;
        let i = (at.floor() as usize).min(SETTLE.len() - 2);
        SETTLE[i] + (SETTLE[i + 1] - SETTLE[i]) * (at - i as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_settle_curve_runs_from_zero_to_one_through_its_points() {
        let ease = settle();
        assert_eq!(ease(0.0), 0.0);
        assert_eq!(ease(1.0), 1.0);
        // Le 21e point (t = 0,5) : 0,8442 — le ressort a déjà fait l'essentiel du chemin.
        assert!((ease(0.5) - 0.8442).abs() < 1e-4);
        // Entre deux points : la droite qui les joint.
        let mid = ease(0.0125);
        assert!(mid > 0.0 && mid < 0.0124, "{mid}");
    }
}
