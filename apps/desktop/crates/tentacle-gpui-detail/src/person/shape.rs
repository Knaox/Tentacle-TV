//! LES COTES de la frise d'une personne, et l'ordre de ses titres. PUR.
use tentacle_client::PersonTitle;

pub const GAP: f32 = 26.0;
/// Jusqu'à tant de titres, la frise garde ses grandes cases.
pub const FEW: usize = 9;
pub const LARGE: f32 = 280.0;
pub const SMALL: f32 = 236.0;
/// La part de l'affiche dans sa case.
pub const POSTER: f32 = 0.44;
/// Le trait et ses points : l'année au-dessus, l'affiche dessous.
pub const DOT: f32 = 15.0;
pub const BELOW: f32 = 26.0;
pub const BETWEEN: f32 = 44.0;

/// Les cotes de la frise.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub columns: usize,
    pub cell: f32,
    pub year: f32,
    pub title: f32,
}

impl Shape {
    /// PUR.
    pub fn of(count: usize, width: f32) -> Self {
        let large = count <= FEW;
        let least = if large { LARGE } else { SMALL };
        let fit = (((width + GAP) / (least + GAP)).floor() as usize).max(1);
        let columns = if large { fit.min(3) } else { fit };
        Self {
            columns,
            cell: (width - GAP * (columns as f32 - 1.0)) / columns as f32,
            year: if large { 60.0 } else { 40.0 },
            title: if large { 30.0 } else { 22.0 },
        }
    }

    pub fn poster(&self) -> (f32, f32) {
        let width = (self.cell * POSTER).round();
        (width, width * 1.5)
    }

    pub fn line_top(&self) -> f32 {
        self.year + 7.0 + (DOT - 3.0) / 2.0
    }

    pub fn row(&self) -> f32 {
        self.year + 7.0 + DOT + BELOW + self.poster().1 + BETWEEN
    }
}

/// Du plus ancien au plus récent ; sans année, à la fin. PUR.
pub fn in_time(titles: &[PersonTitle]) -> Vec<PersonTitle> {
    let mut titles = titles.to_vec();
    titles.sort_by(|a, b| {
        let year = |title: &PersonTitle| title.card.year.unwrap_or(f64::MAX);
        year(a).total_cmp(&year(b))
    });
    titles
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(name: &str, year: Option<f64>) -> PersonTitle {
        serde_json::from_value(serde_json::json!({ "role": null, "card": {
            "id": name, "kind": "Movie", "name": name, "year": year, "episodeCode": null, "overview": null,
            "imageUrl": null, "wide": false, "progressPercent": 0.0, "watched": false,
            "communityRating": null, "selected": false, "episodeCount": null } }))
        .expect("un titre")
    }

    #[test]
    fn a_life_is_told_in_order() {
        let told = in_time(&[title("c", Some(1963.0)), title("?", None), title("a", Some(1940.0))]);
        assert_eq!(
            told.iter().map(|title| title.card.id.as_str()).collect::<Vec<_>>(),
            ["a", "c", "?"]
        );
    }

    #[test]
    fn three_large_cells_then_a_tighter_frieze() {
        let few = Shape::of(3, 1140.0);
        assert_eq!((few.columns, few.poster().0), (3, 160.0));
        let many = Shape::of(80, 1140.0);
        assert!(many.columns == 4 && many.row() < few.row());
        assert_eq!(Shape::of(80, 200.0).columns, 1);
    }
}
