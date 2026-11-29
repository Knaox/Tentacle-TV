//! Le CATALOGUE des réglages tel que le moteur le rend ICI (`accounts/settingsHere`) : ce que
//! l'appareil sait de lui-même (`DeviceSettingsFacts`), la recherche dans les textes rendus.
use std::collections::BTreeMap;

use gpui::Context;
use tentacle_client::{
    AccountsAnswer, AccountsIntent, Client, DeviceSettingsFacts, SettingsHere, SettingsHereAnswer, SettingsHereIntent,
};
use tentacle_gpui_kit::engine::{Refused, Resource};
use tentacle_gpui_kit::i18n;

use super::page::SettingsPage;
use crate::profiles::offer::ProfileOffer;

/// Ce que CET appareil sait faire (le bureau GPUI) ; le verre natif n'y est pas encore.
pub(super) fn facts(offer: Option<&ProfileOffer>, glass_on: bool) -> DeviceSettingsFacts {
    let profile_session = offer.is_some_and(|offer| offer.profile_session);
    DeviceSettingsFacts {
        desktop_app: true,
        // Le hors ligne appartient au COMPTE de l'appareil (`offlineOwner`) : une séance de profil
        // n'en voit rien, ni la rubrique « Téléchargements ».
        downloads: !profile_session,
        hardware_decoding: true,
        // `HdrAutoToggle` : Windows seulement (la bascule de l'écran en HDR).
        hdr_auto: cfg!(target_os = "windows"),
        linux_session: cfg!(target_os = "linux"),
        octave: true,
        // « Liquid Glass » (Apparence) : seulement là où le verre natif est possible (`verre`).
        glass_toggle: tentacle_gpui_kit::glass::setting::capable(),
        liquid_glass: glass_on,
        // « Changer de profil » et « Qui regarde ? » à l'ouverture (`offer.rs`).
        can_switch_profile: offer.is_some_and(|offer| offer.can_switch),
        launch_asked: offer.map(|offer| offer.asked),
        profile_session,
        ..DeviceSettingsFacts::default()
    }
}

pub(super) async fn here(client: Client, facts: DeviceSettingsFacts) -> Result<SettingsHere, Refused> {
    match client
        .ask(AccountsIntent::Here(SettingsHereIntent::SettingsHere { facts }))
        .await?
    {
        AccountsAnswer::Here(SettingsHereAnswer::SettingsHere(here)) => Ok(*here),
        _ => Err(Refused::internal()),
    }
}

/// La part des faits qui change pendant la session (la clé du catalogue gardé).
pub(super) fn facts_key(facts: &DeviceSettingsFacts) -> (bool, Option<bool>, bool, bool) {
    (
        facts.can_switch_profile,
        facts.launch_asked,
        facts.profile_session,
        facts.liquid_glass,
    )
}

impl SettingsPage {
    /// Le catalogue redemandé avec les faits du moment.
    pub(super) fn refresh_here(&mut self, cx: &mut Context<Self>) {
        let facts = facts(
            crate::profiles::offer::current(cx).as_ref(),
            tentacle_gpui_kit::glass::setting::setting_on(cx),
        );
        self.here
            .reload(cx, |page| &mut page.here, move |client| here(client, facts));
    }

    /// La recherche lit les textes du catalogue rendu (`accounts/settingsHereSearch`).
    pub(super) fn search(&mut self, cx: &mut Context<Self>) {
        let query = self.typed(cx);
        let Some(here) = self.here.get().filter(|_| !query.is_empty()) else {
            self.hits = Resource::idle();
            cx.notify();
            return;
        };
        let mut texts = BTreeMap::new();
        let mut keep = |key: String| {
            let text = i18n::tr(&key);
            texts.insert(key, text);
        };
        for section in &here.view.sections {
            keep(format!("settingsWeb:sections.{}.label", section.id));
            for group in &section.groups {
                keep(format!("{}:{}", group.title.ns, group.title.key));
                for entry in &group.entries {
                    keep(format!("{}:{}", entry.label.ns, entry.label.key));
                    keep(format!("{}:{}", entry.description.ns, entry.description.key));
                    if let Some(keywords) = &entry.keywords {
                        keep(format!("{}:{}", keywords.ns, keywords.key));
                    }
                }
            }
        }
        let facts = facts(
            crate::profiles::offer::current(cx).as_ref(),
            tentacle_gpui_kit::glass::setting::setting_on(cx),
        );
        self.hits = Resource::load(
            cx,
            |page: &mut Self| &mut page.hits,
            move |client| async move {
                let intent = SettingsHereIntent::SettingsHereSearch { facts, query, texts };
                match client.ask(AccountsIntent::Here(intent)).await? {
                    AccountsAnswer::Here(SettingsHereAnswer::SettingsHereSearch(hits)) => Ok(hits),
                    _ => Err(Refused::internal()),
                }
            },
        );
    }
}
