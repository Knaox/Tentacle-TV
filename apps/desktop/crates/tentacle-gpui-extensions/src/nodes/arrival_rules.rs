//! Les MESURES du mur des arrivées : combien de colonnes tient la page. Quand une liste en est un et ce qu'une affiche a
//! de ses couleurs, c'est le moteur qui le dit (`tentacle_client::view_wall`).
use tentacle_gpui_kit::cards::{CardSize, density};

pub(super) const GAP: f32 = 20.0;
/// La largeur de repos d'une affiche du mur ; ses colonnes remplissent la page.
const REST: f32 = 196.0;

/// `(largeur, colonnes)` d'un mur qui remplit `width`, à la taille de cartes du moment.
pub(super) fn columns(width: f32) -> (f32, usize) {
    columns_at(density::current(), width)
}

/// La même, à une taille donnée. PUR, testé.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss
)]
fn columns_at(size: CardSize, width: f32) -> (f32, usize) {
    let normal = ((width + GAP) / (REST + GAP)).floor().max(1.0) as usize;
    let count = size.columns(normal) as f32;
    (
        (((width - GAP * (count - 1.0)) / count) * 2.0).floor() / 2.0,
        count as usize,
    )
}

#[cfg(test)]
mod tests {
    use super::super::arrival_words::lines_of;
    use super::*;
    use tentacle_client::{ViewBadge, ViewListItem, ViewProgress, ViewTone};

    fn item(progress: Option<f64>, tone: ViewTone) -> ViewListItem {
        ViewListItem {
            id: "a".into(),
            title: "Un élément".into(),
            subtitle: Some("Ce que c'est".into()),
            text: None,
            image: None,
            icon: None,
            badges: vec![ViewBadge {
                label: "État".into(),
                tone,
                icon: None,
            }],
            meta: vec!["hier".into(), "ici".into(), "là".into()],
            logos: Vec::new(),
            progress: progress.map(|value| ViewProgress {
                value: Some(value),
                label: Some("encore 14 min".into()),
                tone: ViewTone::Info,
                eta_sec: None,
                at: None,
            }),
            subject: None,
            open: None,
            primary: None,
            actions: Vec::new(),
            controls: Vec::new(),
            detail: Vec::new(),
            reveal: None,
            journey: None,
        }
    }

    #[test]
    fn the_wall_fills_its_page() {
        assert_eq!(columns_at(CardSize::Medium, 1140.0), (212.0, 5));
        assert_eq!(columns_at(CardSize::Medium, 100.0).1, 1);
        assert_eq!(columns_at(CardSize::Small, 1140.0).1, 7);
        assert_eq!(columns_at(CardSize::Large, 1140.0).1, 4);
        let lines = lines_of(&item(Some(0.4), ViewTone::Info));
        assert_eq!(lines, ["encore 14 min", "Ce que c'est", "hier"]);
    }
}
