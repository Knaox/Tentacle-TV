//! LA LIGNE DE L'ACCUEIL, une seule à la fois, par ordre d'importance :
//!  1. le groupe a lancé l'affinité et je n'y suis pas ;
//!  2. on regarde un titre dans mon groupe ;
//!  3. je suis dans un groupe ;
//!  4. des invitations attendent ;
//!  5. le compte est dans un groupe sur un AUTRE appareil (masquable).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::super::affinity::model::AffinityKind;
use super::super::affinity::view::AffinityPill;
use super::super::server::view::SessionView;
use super::super::ui_model::WtLabel;
use crate::text::said::Said;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtHomeStripKind")]
pub enum HomeStripKind {
    Affinity,
    Playing,
    Group,
    Invites,
    Elsewhere,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "WtHomeStrip")]
pub struct HomeStrip {
    /// Où mène son geste : à l'app.
    pub kind: HomeStripKind,
    pub text: Said,
    pub action: Said,
    /// Elle se masque d'un geste.
    pub dismissible: bool,
}

pub(super) fn say(key: &str) -> Said {
    Said::key(format!("watchTogether:{key}"))
}

pub(super) fn kind_words(kind: AffinityKind) -> Said {
    say(match kind {
        AffinityKind::Movie => "affinityKindMovie",
        AffinityKind::Series => "affinityKindSeries",
        AffinityKind::Anime => "affinityKindAnime",
    })
}

fn label(label: &WtLabel) -> Said {
    let params = label.params.iter().flatten();
    params.fold(say(label.key), |said, (name, value)| match value {
        Value::Number(number) => said.with(name, number.as_f64().unwrap_or(0.0)),
        value => said.with(name, value.as_str().unwrap_or_default()),
    })
}

pub(super) fn strip(session: &SessionView, pill: Option<&AffinityPill>, hidden: Option<&str>) -> Option<HomeStrip> {
    use HomeStripKind as K;
    let made = |kind, text: Said, action: Said| HomeStrip {
        kind,
        text,
        action,
        dismissible: matches!(kind, K::Affinity | K::Elsewhere),
    };
    if session.is_in_group {
        return Some(match pill {
            Some(pill) => {
                let by = session.places.iter().find(|place| place.user_id == pill.started_by);
                let text = say("affinityPillInvite")
                    .with("name", by.map(|place| place.name.as_str()).unwrap_or_default())
                    .with("kind", kind_words(pill.kind));
                made(K::Affinity, text, say("affinityJoin"))
            }
            None if session.live => made(K::Playing, say("groupPlaybackActive"), say("rejoin")),
            None => made(K::Group, say("yourGroup"), say("openRoom")),
        });
    }
    if !session.invites.is_empty() {
        let count = Said::text(session.invites.len().to_string());
        return Some(made(K::Invites, say("invitations"), count));
    }
    let elsewhere = session.elsewhere.as_ref()?;
    if hidden == Some(elsewhere.group_id.as_str()) {
        return None;
    }
    let text = session.elsewhere_label.as_ref().map(label).unwrap_or(Said::text(""));
    Some(made(K::Elsewhere, text, say("elsewhereJoinHere")))
}
