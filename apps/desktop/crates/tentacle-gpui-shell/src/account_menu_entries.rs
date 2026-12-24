//! CE QUE LE MENU DU COMPTE MONTRE. Les faits se lisent ici ; la règle (`Entries::from`) est PURE, testée.
use gpui::App;
use tentacle_client::SessionView;
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::cards::shared::feature_available;
use tentacle_gpui_kit::{connectivity, route, session};

/// Les faits, tels que la session, le moteur et les zones les disent.
#[derive(Clone, Copy, Default)]
struct Facts {
    /// Un PROFIL de la Famille est ouvert : `Some(invité)`.
    profile: Option<bool>,
    offline: bool,
    /// Hors ligne À LA MAIN : le menu sait en sortir.
    offline_by_hand: bool,
    can_go_offline: bool,
    can_switch: bool,
    is_admin: bool,
    /// La page existe ET la session sait la faire.
    downloads: bool,
    stats: bool,
    settings: bool,
    pair: bool,
    admin: bool,
    help: bool,
    news: bool,
    about: bool,
}

/// Les entrées du menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Entries {
    pub switch: bool,
    pub downloads: bool,
    pub stats: bool,
    pub settings: bool,
    pub pair: bool,
    /// Le mode hors ligne, et s'il est allumé.
    pub offline: Option<bool>,
    pub admin: bool,
    pub help: bool,
    pub news: bool,
    pub about: bool,
}

impl Entries {
    pub(crate) fn of(view: &SessionView, cx: &App) -> Self {
        let page = |path: &str| route::knows(path, cx);
        // Ce que la session sait faire ICI vient du registre du moteur : en direct, ce que seul un serveur
        // rend n'a pas d'entrée (D-25) — jamais une liste en dur.
        let able = |path: &str, feature: &str| page(path) && feature_available(cx, feature);
        Self::from(Facts {
            profile: session::profile_session(cx).map(|profile| profile.guest),
            offline: connectivity::offline(cx),
            offline_by_hand: connectivity::manual(cx),
            can_go_offline: bar::available(BarAction::GoOffline, cx),
            can_switch: bar::available(BarAction::SwitchProfile, cx),
            is_admin: view.is_admin,
            downloads: page("/downloads"),
            stats: able("/stats", "community.stats"),
            settings: page("/settings"),
            pair: able("/pair-device", "account.pairTv"),
            admin: able("/admin", "account.administration"),
            help: able("/support", "community.tickets"),
            news: page("/whats-new"),
            about: page("/about"),
        })
    }

    /// Hors ligne, ce qui exige le serveur se tait, et les téléchargements sont déjà dans la colonne. La
    /// séance d'un PROFIL tait ce que le serveur lui refuse (`profileSessionRefusals`) — sauf la
    /// déconnexion (D-27) : elle ferme le COMPTE de l'appareil, et n'est pas une entrée d'ici.
    fn from(facts: Facts) -> Self {
        let online = !facts.offline;
        let account = facts.profile.is_none();
        let offline = if facts.offline {
            facts.offline_by_hand.then_some(true)
        } else {
            facts.can_go_offline.then_some(false)
        };
        Self {
            switch: facts.can_switch,
            downloads: facts.downloads && online && account,
            stats: facts.stats && online,
            settings: facts.settings,
            pair: facts.pair && online && account,
            offline: offline.filter(|_| account),
            admin: facts.admin && facts.is_admin && online && account,
            help: facts.help && online && facts.profile != Some(true),
            news: facts.news,
            about: facts.about,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: Facts = Facts {
        profile: None,
        offline: false,
        offline_by_hand: false,
        can_go_offline: true,
        can_switch: true,
        is_admin: true,
        downloads: true,
        stats: true,
        settings: true,
        pair: true,
        admin: true,
        help: true,
        news: true,
        about: true,
    };

    #[test]
    fn an_administrator_finds_everything() {
        let entries = Entries::from(ALL);
        assert_eq!(entries.offline, Some(false));
        let rest = Entries {
            offline: None,
            ..entries
        };
        assert_eq!(
            rest,
            Entries {
                switch: true,
                downloads: true,
                stats: true,
                settings: true,
                pair: true,
                offline: None,
                admin: true,
                help: true,
                news: true,
                about: true,
            }
        );
        let plain = Entries::from(Facts { is_admin: false, ..ALL });
        assert!(!plain.admin && plain.pair && plain.help);
    }

    #[test]
    fn a_profile_watches_and_administers_nothing() {
        for guest in [true, false] {
            let entries = Entries::from(Facts {
                profile: Some(guest),
                ..ALL
            });
            assert!(!entries.admin && !entries.pair && !entries.downloads && entries.offline.is_none());
            assert!(entries.switch && entries.stats && entries.settings);
            assert_eq!(entries.help, !guest, "les tickets sont refusés à un invité");
        }
    }

    #[test]
    fn offline_the_switch_says_so_and_only_lets_out_of_a_chosen_mode() {
        let away = Facts {
            offline: true,
            can_go_offline: false,
            ..ALL
        };
        let lost = Entries::from(away);
        assert!(!lost.stats && !lost.admin && !lost.pair && !lost.help && !lost.downloads);
        assert!(lost.settings && lost.about && lost.news);
        assert_eq!(lost.offline, None, "sans réseau, l'interrupteur mentirait");
        let chosen = Entries::from(Facts {
            offline_by_hand: true,
            ..away
        });
        assert_eq!(chosen.offline, Some(true));
    }
}
