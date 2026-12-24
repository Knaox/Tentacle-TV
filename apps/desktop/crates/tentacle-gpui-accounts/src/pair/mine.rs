//! « MES APPAREILS » : ceux que ce compte a connectés. Le serveur les tient en deux listes — les téléphones et les
//! ordinateurs, connectés par code ; les téléviseurs — ; ici, une seule, la plus récente d'abord. D'un téléviseur il
//! sait la dernière activité ; d'un autre appareil, le jour de sa connexion : chaque ligne dit ce qui est su.
use tentacle_client::{PairedDevice, RapidSession};
use tentacle_gpui_kit::icons::Icon;

/// Comment on déconnecte celui-ci.
#[derive(Clone, Debug)]
pub(super) enum Mine {
    Session(RapidSession),
    Television(PairedDevice),
}

impl Mine {
    pub(super) fn name(&self) -> &str {
        match self {
            Self::Session(session) => &session.device_name,
            Self::Television(device) => &device.name,
        }
    }

    /// `tv`, `mobile`, `desktop`, `web`.
    pub(super) fn kind(&self) -> &str {
        match self {
            Self::Session(session) => &session.kind,
            Self::Television(_) => "tv",
        }
    }

    /// L'instant qu'on en sait, en millisecondes.
    fn when(&self) -> Option<i64> {
        match self {
            Self::Session(session) => super::expiry::iso_ms(&session.created_at),
            Self::Television(device) => device.last_seen_ms,
        }
    }
}

/// Une seule liste, la plus récente d'abord ; ceux dont on ne sait rien, à la fin. PUR, testé.
pub(super) fn together(sessions: Vec<RapidSession>, televisions: Vec<PairedDevice>) -> Vec<Mine> {
    let mut mine: Vec<Mine> = sessions
        .into_iter()
        .map(Mine::Session)
        .chain(televisions.into_iter().map(Mine::Television))
        .collect();
    mine.sort_by_key(|device| std::cmp::Reverse(device.when()));
    mine
}

/// Le signe d'une sorte d'appareil.
pub(super) fn glyph(kind: &str) -> Icon {
    match kind {
        "tv" => Icon::Television,
        "mobile" => Icon::DeviceMobile,
        "web" => Icon::Globe,
        _ => Icon::Monitor,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_list_the_latest_first() {
        let session = |name: &str, at: &str| RapidSession {
            id: name.to_owned(),
            device_name: name.to_owned(),
            kind: "mobile".to_owned(),
            origin: "local".to_owned(),
            username: "moi".to_owned(),
            created_at: at.to_owned(),
        };
        let television = |name: &str, last_seen_ms| PairedDevice {
            id: name.to_owned(),
            name: name.to_owned(),
            last_seen_ms,
        };
        let mine = together(
            vec![
                session("ancien", "2026-01-02T00:00:00.000Z"),
                session("récent", "2026-12-20T10:00:00.000Z"),
            ],
            vec![
                television("salon", super::super::expiry::iso_ms("2026-06-01T00:00:00.000Z")),
                television("jamais vue", None),
            ],
        );
        let names: Vec<&str> = mine.iter().map(Mine::name).collect();
        assert_eq!(names, ["récent", "salon", "ancien", "jamais vue"]);
        assert_eq!(mine[1].kind(), "tv");
    }
}
