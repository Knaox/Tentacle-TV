//! LA LIGNE QU'ON TIENT, dans « Personnaliser la colonne » : elle suit la souris, les autres s'écartent, sa
//! place l'attend. PUR, testé — la vue (`bar_editor.rs`) lui dit où est la souris et dessine ce qu'il rend.
//!
//! Tout est posé à une hauteur calculée, portée par un ressort : une ligne qui change de rang, qui passe
//! dans l'autre liste ou qu'on lâche y GLISSE, d'où elle est.
use std::collections::HashMap;

use tentacle_gpui_kit::motion::spring::{Spring, Sprung, TOUCH};

/// Une ligne, et l'écart avec la suivante compris.
pub(crate) const ROW: f32 = 44.0;
const PITCH: f32 = 50.0;
/// Un intertitre, et l'air au-dessus du second.
pub(crate) const CAP: f32 = 30.0;
const SPLIT: f32 = 10.0;
/// Les lignes qui s'écartent : vives, sans rebond.
const ASIDE: Spring = Spring::new(0.26, 0.95);

/// La hauteur de la `at`-ième ligne de la colonne.
fn slot(at: usize) -> f32 {
    CAP + at as f32 * PITCH
}

/// Où commence « Sous Autres », sous une colonne de `count` lignes (vide, sa phrase en prend une).
fn shelf_cap(count: usize) -> f32 {
    slot(count.max(1)) + SPLIT
}

/// La hauteur des deux listes ; vide, chacune garde la place d'une ligne pour le dire.
pub(crate) fn height(column: usize, shelf: usize) -> f32 {
    shelf_cap(column) + CAP + shelf.max(1) as f32 * PITCH - (PITCH - ROW)
}

/// Une ligne : sa hauteur, et de combien elle est soulevée (0 posée, 1 tenue).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    pub(crate) y: Sprung,
    pub(crate) lift: Sprung,
}

struct Held {
    key: String,
    /// Du haut de la ligne à la souris.
    grip: f32,
    /// L'ordre d'avant : abandonnée, elle y revient.
    from: Vec<String>,
}

#[derive(Default)]
pub(crate) struct Shuffle {
    column: Vec<String>,
    shelf: Vec<String>,
    lines: HashMap<String, Line>,
    cap: Option<Sprung>,
    held: Option<Held>,
}

impl Shuffle {
    /// Les deux listes telles que la colonne les rend. Pendant qu'on tient une ligne, le même contenu dans un
    /// autre ordre n'y change rien ; un autre contenu (une extension partie) la fait lâcher.
    pub(crate) fn sync(&mut self, column: Vec<String>, shelf: Vec<String>) {
        if self.held.is_some() {
            let same = |a: &[String], b: &[String]| a.len() == b.len() && a.iter().all(|key| b.contains(key));
            if same(&column, &self.column) {
                self.shelf = shelf;
                self.aim();
                return;
            }
            self.held = None;
        }
        (self.column, self.shelf) = (column, shelf);
        self.aim();
    }

    /// Chaque ligne vise sa place ; une nouvelle y naît.
    fn aim(&mut self) {
        let cap = shelf_cap(self.column.len());
        self.cap.get_or_insert(Sprung::at(cap)).target = cap;
        let places = (self.column.iter().enumerate()).map(|(at, key)| (key, slot(at)));
        let shelf = (self.shelf.iter().enumerate()).map(|(at, key)| (key, cap + slot(at)));
        let mut lines = HashMap::new();
        for (key, y) in places.chain(shelf) {
            let known = self.lines.get(key).copied();
            let mut line = known.unwrap_or(Line {
                y: Sprung::at(y),
                lift: Sprung::at(0.0),
            });
            if self.held().is_none_or(|held| held != key) {
                (line.y.target, line.lift.target) = (y, 0.0);
            }
            lines.insert(key.clone(), line);
        }
        self.lines = lines;
    }

    pub(crate) fn column(&self) -> &[String] {
        &self.column
    }

    /// La ligne qu'on tient.
    pub(crate) fn held(&self) -> Option<&str> {
        self.held.as_ref().map(|held| held.key.as_str())
    }

    /// La hauteur de la place qui l'attend.
    pub(crate) fn waiting(&self) -> Option<f32> {
        let held = self.held()?;
        self.column.iter().position(|key| key == held).map(slot)
    }

    pub(crate) fn line(&self, key: &str) -> Option<Line> {
        self.lines.get(key).copied()
    }

    /// La hauteur de l'intertitre « Sous Autres ».
    pub(crate) fn cap(&self) -> f32 {
        self.cap.map_or(0.0, |cap| cap.value)
    }

    /// Prend une ligne de la colonne, la souris à cette hauteur de la liste.
    pub(crate) fn grab(&mut self, key: &str, pointer: f32) {
        if !self.column.iter().any(|known| known == key) {
            return;
        }
        if let Some(line) = self.lines.get_mut(key) {
            line.lift.target = 1.0;
            self.held = Some(Held {
                key: key.to_owned(),
                grip: (pointer - line.y.value).clamp(0.0, ROW),
                from: self.column.clone(),
            });
        }
    }

    /// La souris bouge : la ligne la suit, et les autres lui font place.
    pub(crate) fn drag(&mut self, pointer: f32) {
        let Some(held) = &self.held else { return };
        let last = slot(self.column.len().saturating_sub(1));
        let y = (pointer - held.grip).clamp(slot(0), last);
        if let Some(line) = self.lines.get_mut(&held.key) {
            line.y = Sprung::at(y);
        }
        let to = ((y - slot(0)) / PITCH).round() as usize;
        let from = self.column.iter().position(|key| *key == held.key);
        if let Some(from) = from.filter(|from| *from != to) {
            let key = self.column.remove(from);
            self.column.insert(to, key);
            self.aim();
        }
    }

    /// Lâchée : elle se pose. Le nouvel ordre, s'il a changé.
    pub(crate) fn drop(&mut self) -> Option<Vec<String>> {
        let held = self.held.take()?;
        self.aim();
        (held.from != self.column).then(|| self.column.clone())
    }

    /// Abandonnée : tout revient. Faux si on ne tenait rien.
    pub(crate) fn cancel(&mut self) -> bool {
        let Some(held) = self.held.take() else {
            return false;
        };
        self.column = held.from;
        self.aim();
        true
    }

    /// Une image ; vrai tant que quelque chose bouge. `still` : le mouvement réduit, tout se pose.
    pub(crate) fn step(&mut self, dt: f32, still: bool) -> bool {
        let mut moving = false;
        let mut advance = |value: &mut Sprung, spring, near| {
            value.step(spring, dt);
            if still || value.rests(near) {
                value.land();
            } else {
                moving = true;
            }
        };
        for line in self.lines.values_mut() {
            advance(&mut line.y, ASIDE, 0.2);
            advance(&mut line.lift, TOUCH, 0.01);
        }
        if let Some(cap) = &mut self.cap {
            advance(cap, ASIDE, 0.2);
        }
        moving
    }
}

#[cfg(test)]
#[path = "bar_editor_lift_tests.rs"]
mod tests;
