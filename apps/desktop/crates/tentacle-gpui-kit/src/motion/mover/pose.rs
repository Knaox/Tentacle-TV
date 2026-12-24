//! La POSE d'un mobile, la façon d'y aller, et un mobile en route : huit ressorts, un par grandeur.
use std::time::Duration;

use gpui::{SceneMarks, SceneMove, point, px};

use crate::glass::SENTINEL_HUE;
use crate::motion::spring::{Spring, Sprung};

/// Où se montre un mobile, par rapport à sa place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub x: f32,
    pub y: f32,
    pub scale: f32,
    pub opacity: f32,
    /// Ce qui en est caché, en parts de sa boîte : en haut, à droite, en bas, à gauche.
    pub hidden: [f32; 4],
    /// Les bords de ses aplats, rentrés d'autant de parts de sa boîte (négatif : ils en sortent), dans le même ordre :
    /// une pastille qui s'étire, une barre qui pousse.
    pub edges: [f32; 4],
}

impl Pose {
    /// Chez lui, entier.
    pub const REST: Self = Self {
        x: 0.0,
        y: 0.0,
        scale: 1.0,
        opacity: 1.0,
        hidden: [0.0; 4],
        edges: [0.0; 4],
    };

    pub const fn at(x: f32, y: f32) -> Self {
        Self { x, y, ..Self::REST }
    }

    /// Un peu plus petit et transparent : d'où paraît ce qui n'était nulle part.
    pub const fn born(scale: f32) -> Self {
        Self {
            scale,
            opacity: 0.0,
            ..Self::REST
        }
    }

    pub(super) fn parts(&self) -> [f32; PARTS] {
        let mut parts = [0.0; PARTS];
        parts[..4].copy_from_slice(&[self.x, self.y, self.scale, self.opacity]);
        parts[4..8].copy_from_slice(&self.hidden);
        parts[8..].copy_from_slice(&self.edges);
        parts
    }

    fn of(parts: [f32; PARTS]) -> Self {
        let four = |from: usize| [parts[from], parts[from + 1], parts[from + 2], parts[from + 3]];
        Self {
            x: parts[0],
            y: parts[1],
            scale: parts[2].max(0.0),
            opacity: parts[3].clamp(0.0, 1.0),
            hidden: four(4).map(|part| part.clamp(0.0, 1.0)),
            edges: four(EDGES),
        }
    }
}

pub(super) const PARTS: usize = 12;
/// Le rang de chaque grandeur.
pub(super) const X: usize = 0;
pub(super) const Y: usize = 1;
const SCALE: usize = 2;
const EDGES: usize = 8;
pub(super) const EDGE_TOP: usize = EDGES;
pub(super) const EDGE_BOTTOM: usize = EDGES + 2;
/// Ce qui ne se voit plus : un quart de point, un demi-point sur une carte, un centième d'opacité.
const NEAR: [f32; PARTS] = [
    0.2, 0.2, 0.0015, 0.008, 0.002, 0.002, 0.002, 0.002, 0.002, 0.002, 0.002, 0.002,
];

/// Comment il y va.
#[derive(Clone, Copy, Debug)]
pub struct Go {
    pub spring: Spring,
    /// Le ressort de la hauteur, s'il diffère : deux ressorts font une courbe au lieu d'une droite.
    pub rise: Option<Spring>,
    pub delay: Duration,
    /// Le point qui ne bouge pas quand l'échelle change, en parts de sa boîte.
    pub pivot: (f32, f32),
    /// Les bords (`edges`, dans leur ordre) qui traînent, et leur ressort.
    pub trail: Option<([bool; 4], Spring)>,
    /// Il porte un verre natif : son habit tant qu'il bouge, le vrai verre fondu par-dessus une fois posé.
    pub glassy: bool,
    /// Arrivé, il n'a plus de clé : un éclat qui s'est éteint, posé sous ce dont il est parti.
    pub once: bool,
    /// Un élan donné à l'échelle au départ (par seconde) : il se soulève en route et se repose.
    pub lift: f32,
    /// De même vers la droite (points par seconde) : un voisin qu'on bouscule.
    pub push: f32,
}

impl Go {
    pub const fn with(spring: Spring) -> Self {
        Self {
            spring,
            rise: None,
            delay: Duration::ZERO,
            pivot: (0.5, 0.5),
            trail: None,
            glassy: false,
            once: false,
            lift: 0.0,
            push: 0.0,
        }
    }

    pub const fn after(self, delay: Duration) -> Self {
        Self { delay, ..self }
    }

    pub const fn around(self, x: f32, y: f32) -> Self {
        Self { pivot: (x, y), ..self }
    }

    pub const fn rising(self, spring: Spring) -> Self {
        Self {
            rise: Some(spring),
            ..self
        }
    }

    pub const fn trailing(self, edges: [bool; 4], spring: Spring) -> Self {
        Self {
            trail: Some((edges, spring)),
            ..self
        }
    }

    pub const fn glassy(self) -> Self {
        Self { glassy: true, ..self }
    }

    pub const fn once(self) -> Self {
        Self { once: true, ..self }
    }

    pub const fn lifted(self, lift: f32) -> Self {
        Self { lift, ..self }
    }

    pub const fn pushed(self, push: f32) -> Self {
        Self { push, ..self }
    }
}

/// Un mobile en route.
pub(super) struct Moving {
    pub(super) parts: [Sprung; PARTS],
    pub(super) how: Go,
    /// Ce qu'il lui reste à attendre, en secondes.
    wait: f32,
    /// Ce qu'on voit de ses verres natifs, de 0 à 1.
    glass: f32,
}

/// Un verre s'éteint, puis se rallume, en ces temps (secondes).
const GLASS_OUT: f32 = 0.034;
const GLASS_IN: f32 = 0.12;

impl Moving {
    pub(super) fn at(pose: Pose, how: Go) -> Self {
        Self {
            parts: pose.parts().map(Sprung::at),
            how,
            wait: how.delay.as_secs_f32(),
            glass: if how.glassy && pose != Pose::REST { 0.0 } else { 1.0 },
        }
    }

    pub(super) fn head_to(&mut self, to: Pose, how: Go) {
        for (part, target) in self.parts.iter_mut().zip(to.parts()) {
            part.target = target;
        }
        (self.how, self.wait) = (how, how.delay.as_secs_f32());
        self.parts[SCALE].velocity += how.lift;
        self.parts[X].velocity += how.push;
    }

    pub(super) fn pose(&self) -> Pose {
        Pose::of(self.parts.map(|part| part.value))
    }

    pub(super) fn target(&self) -> Pose {
        Pose::of(self.parts.map(|part| part.target))
    }

    /// Est-il encore à faire avancer ?
    pub(super) fn is_going(&self) -> bool {
        let moves = |part: &Sprung| part.value != part.target || part.velocity != 0.0;
        self.glass < 1.0 || self.parts.iter().any(moves)
    }

    /// Avance ; rend faux quand il est arrivé.
    pub(super) fn step(&mut self, dt: f32) -> bool {
        let dt = if self.wait > 0.0 {
            self.wait -= dt;
            if self.wait > 0.0 {
                return true;
            }
            -self.wait
        } else {
            dt
        };
        for (at, part) in self.parts.iter_mut().enumerate() {
            let spring = match (at, self.how.trail) {
                (Y, _) => self.how.rise,
                (EDGES.., Some((edges, spring))) if edges[at - EDGES] => Some(spring),
                _ => None,
            };
            part.step(spring.unwrap_or(self.how.spring), dt);
        }
        if self.parts.iter().zip(NEAR).any(|(part, near)| !part.rests(near)) {
            if self.how.glassy {
                self.glass = (self.glass - dt / GLASS_OUT).max(0.0);
            }
            return true;
        }
        self.parts.iter_mut().for_each(Sprung::land);
        self.glass = (self.glass + dt / GLASS_IN).min(1.0);
        self.glass < 1.0
    }

    pub(super) fn shown(&self) -> Option<SceneMove> {
        let pose = self.pose();
        (pose != Pose::REST || self.glass < 1.0).then(|| SceneMove {
            shift: point(px(pose.x), px(pose.y)),
            scale: pose.scale,
            pivot: point(self.how.pivot.0, self.how.pivot.1),
            opacity: pose.opacity,
            inset: (pose.hidden != [0.0; 4]).then_some(pose.hidden),
            edges: (pose.edges != [0.0; 4]).then_some(pose.edges),
            marks: (self.how.glassy && self.glass < 1.0).then_some(SceneMarks {
                hue: SENTINEL_HUE,
                presence: self.glass * self.glass * (3.0 - 2.0 * self.glass),
            }),
        })
    }
}
