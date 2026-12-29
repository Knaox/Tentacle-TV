//! LE RANGEMENT DES RÉGLAGES sur un téléphone et une tablette : quelle page porte chaque entrée du catalogue, dans quel groupe,
//! par ce qu'on vient y faire, ce qui sert souvent en premier — regarder, mettre l'app à son goût, puis soi et ses appareils.
//! Une page dont plus rien n'existe ici disparaît, un groupe vide aussi. Le dessin et le nom d'une page restent à l'app.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HandheldSection {
    Playback,
    Offline,
    Home,
    Appearance,
    Notifications,
    Account,
    Devices,
    Help,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum HandheldGroupId {
    Watch,
    Taste,
    You,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct HandheldGroup {
    pub id: HandheldGroupId,
    pub sections: Vec<HandheldSection>,
}

type Plan = &'static [(HandheldGroupId, &'static [(HandheldSection, &'static [&'static str])])];

const PLAN: Plan = &[
    (
        HandheldGroupId::Watch,
        &[
            (
                HandheldSection::Playback,
                &[
                    "intros",
                    "nextAutoPlay",
                    "stillWatching",
                    "mediaLanguages",
                    "subtitleSize",
                    "subtitlePosition",
                    "dataSaver",
                    "engine",
                    "engineOptions",
                    "advancedOnDesktop",
                ],
            ),
            (
                HandheldSection::Offline,
                &[
                    "offlineTitles",
                    "goOffline",
                    "offlineSpace",
                    "wifiOnly",
                    "backgroundTransfers",
                    "notifyReady",
                    "liveTransfers",
                    "removeAllOffline",
                ],
            ),
        ],
    ),
    (
        HandheldGroupId::Taste,
        &[
            (HandheldSection::Home, &["personalization", "trendingNow"]),
            (
                HandheldSection::Appearance,
                &["theme", "liquidGlass", "language", "bootIntro", "bootSound"],
            ),
            (HandheldSection::Notifications, &["notifications"]),
        ],
    ),
    (
        HandheldGroupId::You,
        &[
            (
                HandheldSection::Account,
                &[
                    "photo",
                    "userName",
                    "password",
                    "family",
                    "switchProfile",
                    "askAtLaunch",
                    "changeServer",
                    "invites",
                    "sessions",
                    "clearCache",
                    "deleteAccount",
                ],
            ),
            (HandheldSection::Devices, &["devices"]),
            (HandheldSection::Help, &["support", "about", "privacyPolicy"]),
        ],
    ),
];

/// Les pages à montrer, d'après ce qui existe ici. PUR.
pub fn groups_of<T>(entries: &BTreeMap<String, T>) -> Vec<HandheldGroup> {
    let shown = |carried: &&'static [&'static str]| carried.iter().any(|entry| entries.contains_key(*entry));
    let groups = PLAN.iter().map(|(id, sections)| HandheldGroup {
        id: *id,
        sections: sections
            .iter()
            .filter(|(_, carried)| shown(carried))
            .map(|(section, _)| *section)
            .collect(),
    });
    groups.filter(|group| !group.sections.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::settings_catalog::settings_catalog;

    fn having(entries: &[&str]) -> BTreeMap<String, ()> {
        entries.iter().map(|entry| ((*entry).to_owned(), ())).collect()
    }

    #[test]
    fn every_setting_of_the_catalog_has_one_page() {
        let placed: Vec<&str> = PLAN
            .iter()
            .flat_map(|(_, sections)| *sections)
            .flat_map(|(_, carried)| *carried)
            .copied()
            .collect();
        let groups = settings_catalog().sections.iter().flat_map(|section| &section.groups);
        let mine = groups.flat_map(|group| &group.entries).filter(|entry| {
            entry
                .platforms
                .as_ref()
                .is_none_or(|platforms| platforms.iter().any(|platform| platform == "mobile"))
        });
        // La phrase des pastilles n'a plus sa ligne : chaque groupe dit sa portée à côté de son titre.
        let mine: Vec<&str> = mine
            .map(|entry| entry.id.as_str())
            .filter(|id| *id != "scopeIntro")
            .collect();
        for id in &mine {
            assert_eq!(placed.iter().filter(|placed| *placed == id).count(), 1, "{id}");
        }
        for id in &placed {
            assert!(mine.contains(id), "{id} n'est plus au catalogue");
        }
    }

    #[test]
    fn a_page_with_nothing_left_is_not_there_nor_its_group() {
        let here = groups_of(&having(&["theme", "about"]));
        assert_eq!(
            here,
            [
                HandheldGroup {
                    id: HandheldGroupId::Taste,
                    sections: vec![HandheldSection::Appearance]
                },
                HandheldGroup {
                    id: HandheldGroupId::You,
                    sections: vec![HandheldSection::Help]
                },
            ]
        );
    }
}
