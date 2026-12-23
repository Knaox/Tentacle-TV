//! LA GÉOMÉTRIE de « Qui regarde ? » : les profils bord à bord, en pleine hauteur (`.who`). Chacun a une
//! PART de la largeur ; celui que l'on désigne en prend 2,3, les autres se serrent. Trop nombreux pour
//! la fenêtre, ils gardent une largeur lisible et la rangée défile. PUR.

/// `.who a:hover { flex-grow: 2.3 }`.
const LIT: f32 = 2.3;
/// En deçà, un nom et un visage ne se lisent plus : la rangée défile.
const NARROWEST: f32 = 132.0;
/// Une image s'élargit d'autant au-delà de sa hauteur avant que ses bords ne montrent les couleurs du
/// profil : recadrée, pas étirée.
const WIDEST: f32 = 1.25;

/// Ce que la rangée montre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Focus {
    /// Personne de désigné : des parts égales.
    None,
    /// Un profil désigné (le pointeur, le clavier).
    Lit(usize),
    /// Un profil choisi : il prend toute la place.
    Alone(usize),
}

/// Les largeurs au repos, pour `count` profils dans `room` points.
pub fn widths(count: usize, focus: Focus, room: f32) -> Vec<f32> {
    if count == 0 {
        return Vec::new();
    }
    if let Focus::Alone(chosen) = focus {
        return (0..count)
            .map(|index| if index == chosen { room } else { 0.0 })
            .collect();
    }
    let lit = match focus {
        // Seul, il a déjà tout.
        Focus::Lit(index) if count > 1 => Some(index),
        _ => None,
    };
    let parts = count as f32 + if lit.is_some() { LIT - 1.0 } else { 0.0 };
    // La plus petite colonne quand une autre s'ouvre : c'est elle qui décide si tout tient.
    let one = if narrow(count, room) < NARROWEST {
        NARROWEST
    } else {
        room / parts
    };
    (0..count)
        .map(|index| if Some(index) == lit { one * LIT } else { one })
        .collect()
}

/// La largeur d'une colonne serrée par sa voisine ouverte : le nom se compose pour elle, et ne change
/// donc jamais de taille sous la main.
pub fn narrow(count: usize, room: f32) -> f32 {
    if count <= 1 {
        return room;
    }
    room / (count as f32 - 1.0 + LIT)
}

/// La colonne serrée telle qu'elle se montre (jamais sous la plus petite).
pub fn narrow_shown(count: usize, room: f32) -> f32 {
    narrow(count, room).max(NARROWEST.min(room))
}

/// La largeur de l'image d'une colonne : celle de la colonne OUVERTE (s'ouvrir la découvre, sans la
/// mettre à une autre échelle), sauf si elle devait s'étirer.
pub fn picture_width(count: usize, room: f32, height: f32) -> f32 {
    let open = widths(count, Focus::Lit(0), room).first().copied().unwrap_or(room);
    if open <= height * WIDEST { open } else { height }
}

/// Entre deux répartitions (`t` de 0 à 1).
pub fn between(from: &[f32], to: &[f32], t: f32) -> Vec<f32> {
    to.iter()
        .enumerate()
        .map(|(index, to)| {
            let from = from.get(index).copied().unwrap_or(*to);
            from + (to - from) * t
        })
        .collect()
}

/// Les bords, au point près et jointifs : une colonne commence où finit la précédente.
pub fn edges(widths: &[f32]) -> Vec<(f32, f32)> {
    let mut at = 0.0;
    widths
        .iter()
        .map(|width| {
            let left = f32::round(at);
            at += width;
            (left, f32::round(at) - left)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(widths: &[f32]) -> f32 {
        widths.iter().sum()
    }

    #[test]
    fn one_to_eight_profiles_fill_the_window_edge_to_edge() {
        for count in 1..=8 {
            for focus in [Focus::None, Focus::Lit(0), Focus::Lit(count - 1), Focus::Alone(0)] {
                let widths = widths(count, focus, 1440.0);
                assert!((total(&widths) - 1440.0).abs() < 0.01, "{count} profils, {focus:?}");
            }
        }
    }

    #[test]
    fn a_crowd_scrolls_and_every_column_stays_readable() {
        let rest = widths(14, Focus::None, 960.0);
        assert!(rest.iter().all(|width| *width == NARROWEST));
        assert!(total(&rest) > 960.0);
        // Ouvrir une colonne ne serre pas les autres : la rangée s'allonge.
        let lit = widths(14, Focus::Lit(3), 960.0);
        assert_eq!(lit[2], NARROWEST);
        assert_eq!(lit[3], NARROWEST * LIT);
    }

    #[test]
    fn a_name_is_composed_for_the_narrowest_state() {
        assert!((narrow(5, 1440.0) - widths(5, Focus::Lit(0), 1440.0)[1]).abs() < 0.01);
        assert_eq!(narrow_shown(14, 960.0), NARROWEST);
        assert_eq!(narrow(1, 1440.0), 1440.0);
    }

    #[test]
    fn a_picture_is_never_stretched() {
        // Seul : son image reste carrée, ses couleurs l'entourent.
        assert_eq!(picture_width(1, 1440.0, 900.0), 900.0);
        // Deux : recadrée d'un cheveu.
        assert!(picture_width(2, 1440.0, 900.0) > 1000.0);
        assert!(picture_width(5, 1440.0, 900.0) < 530.0);
    }

    #[test]
    fn the_columns_touch_at_every_step() {
        let (from, to) = (widths(5, Focus::None, 1440.0), widths(5, Focus::Lit(2), 1440.0));
        for step in 0..=20 {
            let edges = edges(&between(&from, &to, step as f32 / 20.0));
            for pair in edges.windows(2) {
                assert_eq!(pair[0].0 + pair[0].1, pair[1].0);
            }
            assert_eq!(edges[4].0 + edges[4].1, 1440.0);
        }
    }
}
