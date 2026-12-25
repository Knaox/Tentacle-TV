//! Les réglages de CET APPAREIL écrits sans le moteur (`kit::device`, mêmes clés et mêmes
//! valeurs que la référence) : l'économie de données (`DataSaverSetting.tsx`,
//! `tentacle_data_saver` : `auto` · `on` · `off`), les aperçus de bande-annonce au survol et leur
//! délai (`TrailerPreviewSetting.tsx`, `tentacle_trailer_previews` « 1 »/« 0 »,
//! `tentacle_trailer_preview_delay` en millisecondes).
use gpui::{AnyElement, Context, IntoElement, SharedString};
use tentacle_gpui_kit::motion::setting::{self, MotionChoice};
use tentacle_gpui_kit::{device, i18n, t};

use super::controls::toggle_switch;
use super::page::SettingsPage;
use super::segmented::{Segment, segmented, segments};

pub const DATA_SAVER_KEY: &str = "tentacle_data_saver";
pub const PREVIEWS_KEY: &str = "tentacle_trailer_previews";
/// L'ouverture du lancement (« false » la coupe) : allumée d'office.
const BOOT_INTRO_KEY: &str = "tentacle_boot_intro";
const BOOT_SOUND_KEY: &str = "tentacle_boot_sound";
pub const PREVIEW_DELAY_KEY: &str = "tentacle_trailer_preview_delay";
/// `TRAILER_PREVIEW_DELAYS` (shared `previewDelay.ts`), 800 par défaut.
const DELAYS: [&str; 4] = ["500", "800", "1200", "2000"];
const DEFAULT_DELAY: &str = "800";

/// Les aperçus au survol (allumés par défaut).
pub fn previews_on(cx: &gpui::App) -> bool {
    device::get(PREVIEWS_KEY, cx).as_deref() != Some("0")
}

impl SettingsPage {
    /// « Économie de données » : ce que fait le choix en cours, et les trois choix.
    pub(super) fn data_saver(&self, cx: &mut Context<Self>) -> (String, AnyElement) {
        let (value, said) = match device::get(DATA_SAVER_KEY, cx).as_deref() {
            Some("on") => ("on", t!("downloads:saverModeOnHint")),
            Some("off") => ("off", t!("downloads:saverModeOffHint")),
            _ => ("auto", t!("downloads:saverModeAutoHint")),
        };
        let words = [
            ("auto", t!("downloads:saverModeAuto")),
            ("on", t!("downloads:saverModeOn")),
            ("off", t!("downloads:saverModeOff")),
        ];
        let page = cx.entity().downgrade();
        let choice = segmented("dataSaver", value, segments(words), move |id, _, cx| {
            device::set(DATA_SAVER_KEY, id, cx);
            page.update(cx, |_, cx| cx.notify()).ok();
        });
        (said, choice.into_any_element())
    }

    /// « Aperçus de bande-annonce au survol » : l'interrupteur.
    pub(super) fn trailer_previews(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = previews_on(cx);
        let flips = self.flips.get("trailerPreviews").copied().unwrap_or(0);
        toggle_switch(
            "settings.trailerPreviews",
            on,
            flips,
            Box::new(cx.listener(move |page, _, _, cx| {
                *page.flips.entry("trailerPreviews").or_default() += 1;
                device::set(PREVIEWS_KEY, if on { "0" } else { "1" }, cx);
                cx.notify();
            })),
        )
        .into_any_element()
    }

    /// « Liquid Glass » (Apparence) : allumé d'office sur macOS 26 comme la 1.50.0 ; le kit de `verre`
    /// garde la clé `tentacle_liquid_glass`, allume ou coupe le verre et redessine les fenêtres.
    pub(super) fn liquid_glass(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = tentacle_gpui_kit::glass::setting::setting_on(cx);
        let flips = self.flips.get("liquidGlass").copied().unwrap_or(0);
        toggle_switch(
            "settings.liquidGlass",
            on,
            flips,
            Box::new(cx.listener(move |page, _, _, cx| {
                *page.flips.entry("liquidGlass").or_default() += 1;
                tentacle_gpui_kit::glass::setting::set_setting(!on, cx);
                page.refresh_here(cx);
                cx.notify();
            })),
        )
        .into_any_element()
    }

    /// « Délai avant l'aperçu » : quatre segments (seulement les aperçus allumés).
    pub(super) fn trailer_delay(&self, cx: &mut Context<Self>) -> AnyElement {
        let current = device::get(PREVIEW_DELAY_KEY, cx)
            .filter(|value| DELAYS.contains(&value.as_str()))
            .unwrap_or_else(|| DEFAULT_DELAY.to_owned());
        let segments = DELAYS
            .iter()
            .map(|delay| Segment {
                id: delay,
                label: SharedString::from(i18n::tr(&format!("trailerPreview:delay_{delay}"))),
            })
            .collect();
        let page = cx.entity().downgrade();
        segmented("trailerPreviewDelay", &current, segments, move |id, _, cx| {
            device::set(PREVIEW_DELAY_KEY, id, cx);
            page.update(cx, |_, cx| cx.notify()).ok();
        })
        .into_any_element()
    }

    /// Un interrupteur de l'appareil rangé sous une clé à lui : allumé d'office, `(coupé, allumé)` les valeurs gardées.
    fn device_switch(
        id: &'static str,
        key: &'static str,
        (off, on_value): (&'static str, &'static str),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let on = device::get(key, cx).as_deref() != Some(off);
        let toggle = cx.listener(move |_, _, _, cx| {
            device::set(key, if on { off } else { on_value }, cx);
            cx.notify();
        });
        toggle_switch(id, on, 0, toggle).into_any_element()
    }

    /// « Ouvrir la carte » : le résumé et les gestes à côté de l'affiche survolée. Le kit garde la clé et
    /// redessine les fenêtres : le choix vaut tout de suite.
    pub(super) fn card_open(&self, cx: &mut Context<Self>) -> AnyElement {
        let on = tentacle_gpui_kit::cards::open::setting::enabled(cx);
        toggle_switch("settings.cardOpen", on, 0, move |_, _, cx| {
            tentacle_gpui_kit::cards::open::setting::set(!on, cx);
        })
        .into_any_element()
    }

    /// « Animation d'ouverture » : le logo qui s'ouvre sur le premier écran.
    pub(super) fn boot_intro(&self, cx: &mut Context<Self>) -> AnyElement {
        Self::device_switch("settings.bootIntro", BOOT_INTRO_KEY, ("false", "true"), cx)
    }

    /// Le « ta-dum » de l'ouverture : absent, il se joue. Rien à régler quand l'ouverture est coupée.
    pub(super) fn boot_sound(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let opens = device::get(BOOT_INTRO_KEY, cx).as_deref() != Some("false");
        opens.then(|| Self::device_switch("settings.bootSound", BOOT_SOUND_KEY, ("false", "true"), cx))
    }

    /// « Animations » : le kit garde la clé et redessine tout.
    pub(super) fn animations(&self) -> AnyElement {
        let words = [
            ("auto", t!("mueSettings:entries.animations.auto")),
            ("always", t!("mueSettings:entries.animations.always")),
            ("reduced", t!("mueSettings:entries.animations.reduced")),
        ];
        let choice = segmented("animations", setting::choice().key(), segments(words), |id, _, cx| {
            setting::set(MotionChoice::from_key(id), cx);
        });
        choice.into_any_element()
    }

    /// « Ruban de couleurs » : le kit garde la clé et redessine les fenêtres.
    pub(super) fn color_ribbon(&self) -> AnyElement {
        let on = tentacle_gpui_kit::ribbon::setting::enabled();
        toggle_switch("settings.colorRibbon", on, 0, move |_, _, cx| {
            tentacle_gpui_kit::ribbon::setting::set_enabled(!on, cx);
        })
        .into_any_element()
    }
}
