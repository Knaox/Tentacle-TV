//! LE MUR DES ARRIVÉES, ses règles pures : quand une liste en est un, et ce qu'une affiche a de ses couleurs.

use super::model::ViewTone;
use super::model_nodes::{ViewListItem, ViewListLook, ViewThumb};

/// Une liste se montre-t-elle en mur ? L'extension le dit (`look`) ; sinon : des affiches, dont une au moins avance.
pub fn is_wall(look: Option<ViewListLook>, thumb: ViewThumb, items: &[ViewListItem]) -> bool {
    if let Some(look) = look {
        return look == ViewListLook::Wall;
    }
    thumb == ViewThumb::Poster
        && items.iter().any(|item| item.progress.is_some())
        && items.iter().all(|item| item.controls.is_empty())
}

/// Ce que l'affiche a de ses couleurs : son avancement (`value`, celui du moment) ; sinon ce que l'extension en dit
/// (`reveal`) ; sans rien, tout si l'élément est là, rien sinon.
pub fn share_of(item: &ViewListItem, value: Option<f64>) -> f64 {
    let arrived = item.badges.iter().any(|badge| badge.tone == ViewTone::Success);
    match (&item.progress, value) {
        (Some(_), Some(value)) => value,
        _ => item.reveal.unwrap_or(if arrived { 1.0 } else { 0.0 }),
    }
}

#[cfg(test)]
mod tests {
    use super::super::model::{ViewBadge, ViewProgress};
    use super::*;

    fn item(progress: Option<f64>, tone: ViewTone) -> ViewListItem {
        ViewListItem {
            id: "a".into(),
            title: "Un élément".into(),
            subtitle: None,
            text: None,
            image: None,
            icon: None,
            badges: vec![ViewBadge {
                label: "État".into(),
                tone,
                icon: None,
            }],
            meta: Vec::new(),
            logos: Vec::new(),
            progress: progress.map(|value| ViewProgress {
                value: Some(value),
                label: None,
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
        assert!(share_of(&item(None, ViewTone::Brand), None).abs() < 1e-9);
        assert!((share_of(&item(None, ViewTone::Success), None) - 1.0).abs() < 1e-9);
        assert!((share_of(&item(Some(0.4), ViewTone::Info), Some(0.4)) - 0.4).abs() < 1e-9);
    }
}
