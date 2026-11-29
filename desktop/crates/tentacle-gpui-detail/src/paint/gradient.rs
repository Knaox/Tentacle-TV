//! Les DÉGRADÉS du CSS, rastérisés : GPUI ne peint qu'un dégradé linéaire à DEUX arrêts, or les
//! voiles de la scène (`theme/scrims.css`, `surfaces.css`) en ont jusqu'à huit, une diagonale à
//! 72° et un radial. On calcule donc la pile de voiles une fois, à basse définition (un texel
//! pour `CELL` points), et la carte graphique l'étire en bilinéaire : un dégradé est lisse, le
//! résultat est celui du CSS au niveau près.
//!
//! Règles du CSS reprises à la lettre : la ligne d'un dégradé linéaire d'angle θ mesure
//! `|l·sin θ| + |h·cos θ|` ; un arrêt sans place se répartit entre ses voisins ; les couleurs
//! s'interpolent en alpha PRÉMULTIPLIÉ ; les calques se composent en « source-over ».

/// Une couleur en composantes droites (non prémultipliées), 0 à 1.
pub type Rgba = [f32; 4];

/// La place d'un arrêt sur la ligne du dégradé (toutes les formes du CSS ; les voiles de la scène
/// n'emploient encore que les parts).
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(not(test), allow(dead_code))]
pub enum At {
    /// Une part de la ligne (0 à 1).
    Part(f32),
    /// Des points depuis le début.
    Points(f32),
    /// Des points avant la fin (`calc(100% - 56px)`).
    FromEnd(f32),
    /// Répartie entre ses voisines.
    Auto,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    pub color: Rgba,
    pub at: At,
}

pub const fn stop(color: Rgba, at: At) -> Stop {
    Stop { color, at }
}

/// La forme d'un calque.
#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// `linear-gradient(<angle>deg, …)` : 0 = vers le haut, 90 = vers la droite, 180 = vers le bas.
    Linear { angle_deg: f32 },
    /// `radial-gradient(<rx>% <ry>% at <cx>% <cy>%, …)`, en parts de la boîte.
    Radial { rx: f32, ry: f32, cx: f32, cy: f32 },
}

/// Un calque : sa forme, ses arrêts, et SA boîte dans la toile (en points).
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub shape: Shape,
    pub stops: Vec<Stop>,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// Les arrêts résolus en parts de la ligne, croissantes (règles du CSS).
pub(super) fn resolve(stops: &[Stop], length: f32) -> Vec<(f32, Rgba)> {
    let mut places: Vec<Option<f32>> = stops
        .iter()
        .map(|stop| match stop.at {
            At::Part(part) => Some(part),
            At::Points(points) if length > 0.0 => Some(points / length),
            At::FromEnd(points) if length > 0.0 => Some(1.0 - points / length),
            At::Points(_) | At::FromEnd(_) => Some(0.0),
            At::Auto => None,
        })
        .collect();
    if let Some(first) = places.first_mut()
        && first.is_none()
    {
        *first = Some(0.0);
    }
    if let Some(last) = places.last_mut()
        && last.is_none()
    {
        *last = Some(1.0);
    }
    // Un arrêt ne recule jamais derrière celui d'avant.
    let mut floor = f32::NEG_INFINITY;
    for place in places.iter_mut().flatten() {
        *place = place.max(floor);
        floor = *place;
    }
    // Les arrêts sans place : à intervalles égaux entre leurs voisins placés.
    let mut index = 0;
    while index < places.len() {
        if places[index].is_some() {
            index += 1;
            continue;
        }
        let start = index - 1;
        let end = (index..places.len()).find(|&i| places[i].is_some()).unwrap_or(index);
        let (from, to) = (places[start].unwrap_or(0.0), places[end].unwrap_or(1.0));
        for (gap, place) in places.iter_mut().enumerate().take(end).skip(index) {
            *place = Some(from + (to - from) * (gap - start) as f32 / (end - start) as f32);
        }
        index = end;
    }
    places
        .into_iter()
        .zip(stops)
        .map(|(place, stop)| (place.unwrap_or(0.0), stop.color))
        .collect()
}

/// La couleur PRÉMULTIPLIÉE d'un dégradé à la part `t` de sa ligne.
fn sample(stops: &[(f32, Rgba)], t: f32) -> Rgba {
    let premultiplied = |c: Rgba| [c[0] * c[3], c[1] * c[3], c[2] * c[3], c[3]];
    let Some(first) = stops.first() else {
        return [0.0; 4];
    };
    if t <= first.0 {
        return premultiplied(first.1);
    }
    for pair in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (pair[0], pair[1]);
        if t <= t1 {
            let k = if t1 > t0 { (t - t0) / (t1 - t0) } else { 1.0 };
            let (a, b) = (premultiplied(c0), premultiplied(c1));
            return [0, 1, 2, 3].map(|i| a[i] + (b[i] - a[i]) * k);
        }
    }
    premultiplied(stops[stops.len() - 1].1)
}

impl Layer {
    /// La couleur prémultipliée du calque au point (`x`, `y`) de la toile ; rien hors de sa boîte.
    pub(super) fn color_at(&self, resolved: &[(f32, Rgba)], x: f32, y: f32) -> Rgba {
        let (lx, ly) = (x - self.x, y - self.y);
        if lx < 0.0 || ly < 0.0 || lx > self.width || ly > self.height {
            return [0.0; 4];
        }
        let t = match self.shape {
            Shape::Linear { angle_deg } => {
                let (sin, cos) = angle_deg.to_radians().sin_cos();
                let length = (self.width * sin).abs() + (self.height * cos).abs();
                if length <= 0.0 {
                    0.0
                } else {
                    ((lx - self.width / 2.0) * sin - (ly - self.height / 2.0) * cos) / length + 0.5
                }
            }
            Shape::Radial { rx, ry, cx, cy } => {
                let dx = (lx - cx * self.width) / (rx * self.width).max(f32::EPSILON);
                let dy = (ly - cy * self.height) / (ry * self.height).max(f32::EPSILON);
                (dx * dx + dy * dy).sqrt()
            }
        };
        sample(resolved, t)
    }

    pub(super) fn line_length(&self) -> f32 {
        match self.shape {
            Shape::Linear { angle_deg } => {
                let (sin, cos) = angle_deg.to_radians().sin_cos();
                (self.width * sin).abs() + (self.height * cos).abs()
            }
            Shape::Radial { rx, .. } => rx * self.width,
        }
    }
}

/// La grille de texels d'une toile : le texel (`i`, `j`) vaut la toile au point
/// (`origin_x + (i + 0,5)·cell`, `origin_y + (j + 0,5)·cell`).
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub columns: u32,
    pub rows: u32,
    pub cell: f32,
    pub origin_x: f32,
    pub origin_y: f32,
}

/// La pile de calques (du premier peint au dernier), en BGRA droit 8 bits, sur cette grille ;
/// `canvas` : la taille de la toile, en points.
pub fn rasterize(layers: &[Layer], grid: Grid, canvas: (f32, f32)) -> Vec<u8> {
    let Grid {
        columns,
        rows,
        cell,
        origin_x,
        origin_y,
    } = grid;
    let resolved: Vec<Vec<(f32, Rgba)>> = layers
        .iter()
        .map(|layer| resolve(&layer.stops, layer.line_length()))
        .collect();
    let mut out = Vec::with_capacity((columns * rows * 4) as usize);
    for row in 0..rows {
        // Un texel qui déborde de la toile répète son bord : étiré, le voile ne s'éclaircit pas au
        // bord (le décor y reparaîtrait en un trait).
        let y = (origin_y + (row as f32 + 0.5) * cell).clamp(0.0, canvas.1);
        for column in 0..columns {
            let x = (origin_x + (column as f32 + 0.5) * cell).clamp(0.0, canvas.0);
            // Composition « source-over » en prémultiplié.
            let mut acc = [0.0f32; 4];
            for (layer, stops) in layers.iter().zip(&resolved) {
                let src = layer.color_at(stops, x, y);
                let keep = 1.0 - src[3];
                acc = [0, 1, 2, 3].map(|i| src[i] + acc[i] * keep);
            }
            let alpha = acc[3];
            let straight = |value: f32| if alpha > 0.0 { value / alpha } else { 0.0 };
            let byte = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;
            out.extend_from_slice(&[
                byte(straight(acc[2])),
                byte(straight(acc[1])),
                byte(straight(acc[0])),
                byte(alpha),
            ]);
        }
    }
    out
}
