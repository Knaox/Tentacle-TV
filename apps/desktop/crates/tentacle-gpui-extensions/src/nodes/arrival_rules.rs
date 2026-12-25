//! Les RÈGLES du mur des arrivées, pures : quand une liste en est un, ce qu'une affiche a de ses couleurs, combien de
//! colonnes tient la page.
use tentacle_client::{ViewListItem, ViewListLook, ViewThumb, ViewTone};
use tentacle_gpui_kit::cards::{CardSize, density};

pub(super) const GAP: f32 = 20.0;
/// La largeur de repos d'une affiche du mur ; ses colonnes remplissent la page.
const REST: f32 = 196.0;

/// Une liste se montre-t-elle en mur ? L'extension le dit (`look`) ; sinon : des affiches, dont une au moins avance.
/// PUR, testé.
pub(super) fn is_wall(look: Option<ViewListLook>, thumb: ViewThumb, items: &[ViewListItem]) -> bool {
    if let Some(look) = look {
        return look == ViewListLook::Wall;
    }
    thumb == ViewThumb::Poster
        && items.iter().any(|item| item.progress.is_some())
        && items.iter().all(|item| item.controls.is_empty())
}

/// Ce que l'affiche a de ses couleurs : son avancement ; sinon ce que l'extension en dit (`reveal`) ; sans rien, tout si
/// l'élément est là, rien sinon. PUR, testé.
#[allow(clippy::cast_possible_truncation)]
pub(super) fn share_of(item: &ViewListItem, value: Option<f64>) -> f32 {
    let arrived = item.badges.iter().any(|badge| badge.tone == ViewTone::Success);
    match (&item.progress, value) {
        (Some(_), Some(value)) => value as f32,
        _ => item
            .reveal
            .map_or(if arrived { 1.0 } else { 0.0 }, |share| share as f32),
    }
}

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
    use tentacle_client::{ViewBadge, ViewProgress};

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
    fn a_list_of_posters_that_arrive_is_a_wall() {
        let (coming, waiting) = (item(Some(0.4), ViewTone::Info), item(None, ViewTone::Brand));
        assert!(is_wall(None, ViewThumb::Poster, &[coming.clone(), waiting.clone()]));
        assert!(!is_wall(None, ViewThumb::Square, std::slice::from_ref(&coming)));
        assert!(!is_wall(None, ViewThumb::Poster, std::slice::from_ref(&waiting)));
        // L'extension tranche, si elle le dit.
        assert!(is_wall(Some(ViewListLook::Wall), ViewThumb::Poster, &[waiting]));
        assert!(!is_wall(Some(ViewListLook::Rows), ViewThumb::Poster, &[coming]));
    }

    #[test]
    fn what_waits_is_gray_and_what_is_here_has_all_its_colors() {
        assert_eq!(share_of(&item(None, ViewTone::Brand), None), 0.0);
        assert_eq!(share_of(&item(None, ViewTone::Success), None), 1.0);
        assert!((share_of(&item(Some(0.4), ViewTone::Info), Some(0.4)) - 0.4).abs() < 1e-6);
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
