//! Les MOUVEMENTS de la pile (`SwipeStackCard.tsx`) : les cartes qui avancent d'un rang (ressort
//! 420 / 32), la carte jugée qui part du point où on l'a lâchée vers son côté (`exit_from`, 220 ms,
//! `ease-out`, en s'effaçant), celle qu'« annuler » rend (0,92 → 1, en fondu), le glisser qui suit
//! la souris et la carte lâchée avant le seuil qui revient (ressort). GPUI n'a pas de rotation :
//! la carte glisse sans pencher (écart, `rapport.md`).
use std::time::Instant;

use serde_json::Value;
use tentacle_client::{DragPoint, SwipeVerdict};
use tentacle_gpui_kit::theme;

/// Un ressort de framer-motion (masse 1, départ au repos) : la part du chemin faite à `t` secondes.
pub fn spring(t: f32, stiffness: f32, damping: f32) -> f32 {
    let omega = stiffness.sqrt();
    let zeta = damping / (2.0 * omega);
    if zeta >= 1.0 {
        return 1.0 - (-omega * t).exp() * (1.0 + omega * t);
    }
    let damped = omega * (1.0 - zeta * zeta).sqrt();
    let decay = (-zeta * omega * t).exp();
    1.0 - decay * ((damped * t).cos() + zeta * omega / damped * (damped * t).sin())
}

/// Le ressort est-il posé (à moins d'un millième, et lent) ?
pub fn spring_done(t: f32, stiffness: f32, damping: f32) -> bool {
    let decay = (-(damping / 2.0) * t).exp();
    t > 0.05 && decay < 0.002 && (1.0 - spring(t, stiffness, damping)).abs() < 0.002
}

/// `SPRING` de la pile.
pub const STACK: (f32, f32) = (420.0, 32.0);

fn since(at: Instant) -> f32 {
    at.elapsed().as_secs_f32()
}

fn key_of(card: &Value) -> String {
    card.get("key").and_then(Value::as_str).unwrap_or_default().to_owned()
}

/// Une carte jugée, qui part.
pub struct Leaving {
    pub card: Value,
    pub from: DragPoint,
    pub to: DragPoint,
    pub started: Instant,
}

/// Un appui lâché sans avoir glissé de plus de `TAP_SLOP` points : un CLIC sur la carte (12/12).
const TAP_SLOP: f32 = 6.0;

/// Le glisser en cours : où la souris a pris la carte, où elle est, sa vitesse, et le plus grand
/// écart atteint (un aller-retour n'est pas un clic).
#[derive(Clone, Copy)]
pub struct Drag {
    pub origin: (f32, f32),
    pub offset: (f32, f32),
    pub velocity: (f32, f32),
    pub at: Instant,
    pub travel: f32,
}

impl Drag {
    /// L'appui qui commence un glisser, à cette place.
    pub fn at(x: f32, y: f32) -> Self {
        Self {
            origin: (x, y),
            offset: (0.0, 0.0),
            velocity: (0.0, 0.0),
            at: Instant::now(),
            travel: 0.0,
        }
    }
}

#[derive(Default)]
pub struct DeckMotion {
    keys: Vec<String>,
    /// Les cartes viennent d'avancer d'un rang.
    shifted: Option<Instant>,
    /// La carte rendue par « annuler » (ou revenue d'un geste non enregistré).
    entering: Option<(String, Instant)>,
    pub leaving: Vec<Leaving>,
    /// Le verdict que CET appareil vient de donner : il oriente la sortie de la carte.
    pending: Option<(SwipeVerdict, DragPoint)>,
    pub drag: Option<Drag>,
    /// Lâchée avant le seuil : elle revient de là (ressort).
    back: Option<((f32, f32), Instant)>,
    /// La largeur de la fenêtre au verdict (`window.innerWidth`).
    width: f32,
    last_top: Option<Value>,
}

impl DeckMotion {
    /// Le verdict part d'ici : la carte du dessus sortira de ce côté, depuis la place du glisser ;
    /// `width` : la largeur de la fenêtre.
    pub fn judged(&mut self, verdict: SwipeVerdict, width: f32) {
        let from = self
            .drag
            .take()
            .map(|drag| DragPoint {
                x: f64::from(drag.offset.0),
                y: 0.0,
            })
            .unwrap_or_default();
        self.width = width;
        self.pending = Some((verdict, from));
    }

    /// La file a changé (vue du moteur) : qui avance, qui part, qui revient.
    pub fn follow(&mut self, cards: &[Value]) {
        let keys: Vec<String> = cards.iter().map(key_of).collect();
        let old_top = self.keys.first().cloned();
        let new_top = keys.first().cloned();
        if old_top != new_top {
            let advanced = old_top.is_some() && (new_top.is_none() || self.keys.get(1) == new_top.as_ref());
            if advanced {
                if let (Some((verdict, from)), Some(card)) = (self.pending.take(), self.last_top.take()) {
                    // La vue n'a plus la carte partie : on la redessine d'après la précédente.
                    let to = verdict.exit_from(f64::from(self.width), from);
                    self.leaving.push(Leaving {
                        card,
                        from,
                        to,
                        started: Instant::now(),
                    });
                }
                self.shifted = Some(Instant::now());
            } else if let (Some(top), true) = (new_top, old_top.is_some()) {
                // « Annuler » (ou un geste non enregistré) : la carte revient en haut.
                self.entering = Some((top, Instant::now()));
            }
            self.drag = None;
            self.back = None;
        }
        self.pending = None;
        self.last_top = cards.first().cloned();
        self.keys = keys;
    }

    /// Le rang apparent d'une carte (les cartes qui avancent viennent du rang suivant).
    pub fn depth(&self, depth: usize) -> f32 {
        let lag = self.shifted.map_or(0.0, |at| 1.0 - spring(since(at), STACK.0, STACK.1));
        depth as f32 + lag
    }

    /// L'opacité d'une carte et, pendant son entrée, son échelle (`initial: { opacity: 0, scale: 0.92 }`).
    pub fn entrance(&self, key: &str, depth: usize) -> (f32, Option<f32>) {
        let entering = self.entering.as_ref().filter(|(top, _)| top == key && depth == 0);
        let fresh = self.shifted.filter(|_| depth == 2);
        match entering.map(|(_, at)| *at).or(fresh) {
            Some(at) => {
                let t = spring(since(at), STACK.0, STACK.1);
                let rest = 1.0 - 0.05 * depth as f32;
                (t.clamp(0.0, 1.0), Some(0.92 + (rest - 0.92) * t))
            }
            None => (1.0, None),
        }
    }

    /// L'écart horizontal de la carte du dessus : le glisser, ou son retour.
    pub fn top_offset(&self) -> (f32, f32) {
        if let Some(drag) = self.drag {
            return drag.offset;
        }
        self.back.map_or((0.0, 0.0), |((x, y), at)| {
            let left = 1.0 - spring(since(at), STACK.0, STACK.1);
            (x * left, y * left)
        })
    }

    /// L'appui est lâché SANS avoir glissé : c'est un clic (la carte n'a pas bougé, rien ne revient).
    pub fn tapped(&mut self) -> bool {
        let tap = self.drag.is_some_and(|drag| drag.travel <= TAP_SLOP);
        if tap {
            self.drag = None;
        }
        tap
    }

    /// Le glisser est lâché : un verdict s'il passe le seuil (à l'horizontale seulement), sinon
    /// la carte revient.
    pub fn release(&mut self) -> Option<SwipeVerdict> {
        let drag = self.drag?;
        let verdict = SwipeVerdict::from_drag(f64::from(drag.offset.0), 0.0, f64::from(drag.velocity.0), 0.0)
            .filter(|verdict| matches!(verdict, SwipeVerdict::Like | SwipeVerdict::Dislike));
        if verdict.is_none() {
            self.drag = None;
            self.back = Some((drag.offset, Instant::now()));
        }
        verdict
    }

    /// Une carte qui part : sa place et son opacité à cet instant.
    pub fn leaving_at(leaving: &Leaving) -> (f32, f32, f32) {
        let t = (since(leaving.started) / theme::DURATION_BASE.as_secs_f32()).clamp(0.0, 1.0);
        let eased = (theme::ease_out())(t);
        let lerp = |a: f64, b: f64| (a + (b - a) * f64::from(eased)) as f32;
        (
            lerp(leaving.from.x, leaving.to.x),
            lerp(leaving.from.y, leaving.to.y),
            1.0 - eased,
        )
    }

    /// Encore en mouvement : la vue redemande une image. Les sorties finies sont oubliées.
    pub fn running(&mut self) -> bool {
        let base = theme::DURATION_BASE.as_secs_f32();
        self.leaving.retain(|leaving| since(leaving.started) < base);
        let settling = |at: Option<Instant>| at.is_some_and(|at| !spring_done(since(at), STACK.0, STACK.1));
        if !settling(self.shifted) {
            self.shifted = None;
        }
        if !settling(self.entering.as_ref().map(|(_, at)| *at)) {
            self.entering = None;
        }
        if !settling(self.back.map(|(_, at)| at)) {
            self.back = None;
        }
        !self.leaving.is_empty() || self.shifted.is_some() || self.entering.is_some() || self.back.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::{STACK, spring, spring_done};

    #[test]
    fn le_ressort_part_de_zero_et_se_pose_sur_un() {
        assert!(spring(0.0, STACK.0, STACK.1).abs() < 1e-6);
        assert!((spring(2.0, STACK.0, STACK.1) - 1.0).abs() < 1e-3);
        assert!(spring_done(2.0, STACK.0, STACK.1));
        assert!(!spring_done(0.05, STACK.0, STACK.1));
    }

    #[test]
    fn le_ressort_du_match_rebondit() {
        // 260 / 18 (l'affiche du match) dépasse sa cible avant de s'y poser.
        let peak = (1..100)
            .map(|step| spring(step as f32 * 0.01, 260.0, 18.0))
            .fold(0.0_f32, f32::max);
        assert!(peak > 1.05, "dépassement : {peak}");
    }
}
