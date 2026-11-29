//! Réglages › Famille : « Demander qui regarde à l'ouverture » (`AskAtLaunchSection.tsx`,
//! `useAskAtLaunch.ts`) — le réglage de CET appareil, jumeau de la case « Ne plus proposer à la
//! prochaine ouverture » de « Qui regarde ? » : rallumé, le profil retenu s'efface ; éteint, le
//! profil en cours est retenu. Coupé par l'administration : la phrase seule, sans interrupteur.
use gpui::{AnyElement, Context, IntoElement, SharedString};
use tentacle_gpui_kit::t;

use super::controls::toggle_switch;
use super::page::SettingsPage;
use crate::profiles::offer;

impl SettingsPage {
    /// La phrase de la ligne et son interrupteur.
    pub(super) fn ask_at_launch(&self, cx: &mut Context<Self>) -> (SharedString, Option<AnyElement>) {
        let Some(found) = offer::current(cx) else {
            return (SharedString::default(), None);
        };
        let said = if !found.allowed {
            t!("profilePicker:launchSetting.adminOff")
        } else if found.proposes {
            t!("profilePicker:launchSetting.on")
        } else if let Some(name) = &found.stay_name {
            t!("profilePicker:launchSetting.stayHere", name = name)
        } else {
            t!("profilePicker:launchSetting.off")
        };
        let flips = self.flips.get("askAtLaunch").copied().unwrap_or(0);
        let toggle = found.allowed.then(|| {
            let on = found.proposes;
            toggle_switch(
                "settings.askAtLaunch",
                on,
                flips,
                Box::new(cx.listener(move |page, _, _, cx| {
                    *page.flips.entry("askAtLaunch").or_default() += 1;
                    offer::set_asks(!on, cx);
                    cx.notify();
                })),
            )
            .into_any_element()
        });
        (said.into(), toggle)
    }
}
