//! QUI EST DANS LA SALLE : les places que rend le moteur (`watch_together::hall`), avec leur nom et leur mot dans la
//! langue de l'app.
use tentacle_client::{WtAvatarFace, WtMemberStatus, WtPlace, WtSessionView};
use tentacle_gpui_kit::{i18n, t};

#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub id: String,
    pub name: String,
    pub state: String,
    pub face: WtAvatarFace,
    pub status: WtMemberStatus,
    /// Pas encore là, ou parti.
    pub away: bool,
    /// Ce compte peut lui rendre sa place.
    pub can_kick: bool,
}

/// Les places du moteur (`WtSessionView::places`), dites dans la langue de l'app.
pub fn places(view: &WtSessionView) -> Vec<Place> {
    let of = |(rank, place): (usize, &WtPlace)| {
        let word = place.state_key.map(|key| i18n::tr(&format!("watchTogether:{key}")));
        Place {
            id: if place.invited {
                format!("invited-{rank}")
            } else {
                place.user_id.clone()
            },
            name: if place.is_self {
                t!("watchTogether:you")
            } else {
                place.name.clone()
            },
            state: match (place.is_host, word) {
                (true, Some(word)) => format!("{} · {word}", t!("watchTogether:host")),
                (true, None) => t!("watchTogether:host"),
                (false, word) => word.unwrap_or_default(),
            },
            face: place.face.clone(),
            status: place.status,
            away: place.away,
            can_kick: place.can_kick,
        }
    };
    view.places.iter().enumerate().map(of).collect()
}
