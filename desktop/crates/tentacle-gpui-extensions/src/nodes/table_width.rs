//! La LARGEUR d'une colonne de tableau, tirée de son contenu — comme un tableau du web se dimensionne
//! lui-même. La référence (le tableau des droits d'une page d'extension) donne aux colonnes de champs
//! et de mots 6 à 12,5 rem et laisse le reste à la première, qui nomme la rangée : un champ à
//! interrupteur ne se coupe pas, une phrase d'état non plus (« Comme tout le monde »). PUR, testé.
use tentacle_client::{ViewCell, ViewColumn, ViewFieldKind, ViewRow};

/// Une colonne de mots ne descend pas sous 64 ni ne dépasse 200 (12,5 rem) : au-delà, elle se coupe.
const MIN: f32 = 64.0;
const MAX: f32 = 200.0;
/// L'avance moyenne d'un caractère : 14 points pour une cellule, 12 (gras) pour l'en-tête et la pastille.
const CELL_CHAR: f32 = 7.4;
const SMALL_CHAR: f32 = 6.6;

fn chars(text: &str) -> f32 {
    #[allow(clippy::cast_precision_loss)]
    let count = text.chars().count() as f32;
    count
}

/// La place que demande UNE cellule (0 si elle est vide).
fn cell_width(cell: &ViewCell) -> f32 {
    let mut width: f32 = 0.0;
    if let Some(text) = &cell.text {
        width = width.max(chars(text) * CELL_CHAR);
    }
    if let Some(badge) = &cell.badge {
        // La pastille : son mot, ses marges (10 de chaque côté) et son icône éventuelle.
        let icon = if badge.icon.is_some() { 18.0 } else { 0.0 };
        width = width.max(chars(&badge.label) * SMALL_CHAR + 20.0 + icon);
    }
    if let Some(control) = &cell.control {
        width = width.max(match control.kind {
            // L'interrupteur (44) et sa respiration : 6,5 rem.
            ViewFieldKind::Toggle => 104.0,
            // Le nombre en pose en ligne (128) : 8,5 rem.
            ViewFieldKind::Number => 136.0,
            _ => MAX,
        });
    }
    width
}

/// La largeur de la colonne `index` (`None` : la première, qui prend le reste).
pub(super) fn column_width(index: usize, column: &ViewColumn, rows: &[ViewRow]) -> Option<f32> {
    if index == 0 {
        return None;
    }
    let content = rows
        .iter()
        .filter_map(|row| row.cells.get(index))
        .map(cell_width)
        .fold(chars(&column.label) * SMALL_CHAR, f32::max);
    Some(content.ceil().clamp(MIN, MAX))
}

#[cfg(test)]
mod tests {
    use super::column_width;
    use tentacle_client::{ViewAlign, ViewBadge, ViewCell, ViewColumn, ViewRow, ViewTone};

    fn column(label: &str) -> ViewColumn {
        ViewColumn {
            key: label.into(),
            label: label.into(),
            align: ViewAlign::Start,
        }
    }

    fn row(cells: Vec<ViewCell>) -> ViewRow {
        ViewRow {
            id: "r".into(),
            cells,
            actions: Vec::new(),
            open: None,
        }
    }

    fn text(value: &str) -> ViewCell {
        ViewCell {
            text: Some(value.into()),
            badge: None,
            control: None,
        }
    }

    #[test]
    fn la_premiere_colonne_prend_le_reste() {
        assert_eq!(column_width(0, &column("Compte"), &[]), None);
    }

    #[test]
    fn une_colonne_de_mots_suit_son_plus_long_mot_sans_depasser_200() {
        let rows = [row(vec![text("x"), text("Comme tout le monde")])];
        let width = column_width(1, &column("État"), &rows).unwrap();
        assert!(width > 130.0 && width <= 200.0, "{width}");
        let long = [row(vec![text("x"), text(&"m".repeat(80))])];
        assert_eq!(column_width(1, &column("État"), &long), Some(200.0));
        assert_eq!(
            column_width(1, &column("Auj."), &[row(vec![text("x"), text("3")])]),
            Some(64.0)
        );
    }

    #[test]
    fn une_pastille_compte_ses_marges() {
        let badge = ViewCell {
            text: None,
            badge: Some(ViewBadge {
                label: "Réglage propre".into(),
                tone: ViewTone::Info,
                icon: None,
            }),
            control: None,
        };
        let width = column_width(1, &column("État"), &[row(vec![text("x"), badge])]).unwrap();
        assert!(width >= 112.0, "{width}");
    }
}
