//! Les réglages de CET APPAREIL écrits sans le moteur (`kit::device`, mêmes clés et mêmes
//! valeurs que la référence) : l'économie de données (`DataSaverSetting.tsx`,
//! `tentacle_data_saver` : `auto` · `on` · `off`), les aperçus de bande-annonce au survol et leur
//! délai (`TrailerPreviewSetting.tsx`, `tentacle_trailer_previews` « 1 »/« 0 »,
//! `tentacle_trailer_preview_delay` en millisecondes).
use gpui::{AnyElement, Context, IntoElement, SharedString};
use tentacle_gpui_kit::{Icon, device, i18n, t};

use super::controls::{ChoiceTile, choice_tiles, toggle_switch};
use super::page::SettingsPage;
use super::segmented::{Segment, segmented};

pub const DATA_SAVER_KEY: &str = "tentacle_data_saver";
pub const PREVIEWS_KEY: &str = "tentacle_trailer_previews";
pub const PREVIEW_DELAY_KEY: &str = "tentacle_trailer_preview_delay";
/// `TRAILER_PREVIEW_DELAYS` (shared `previewDelay.ts`), 800 par défaut.
const DELAYS: [&str; 4] = ["500", "800", "1200", "2000"];
const DEFAULT_DELAY: &str = "800";

/// Les aperçus au survol (allumés par défaut).
pub fn previews_on(cx: &gpui::App) -> bool {
    device::get(PREVIEWS_KEY, cx).as_deref() != Some("0")
}

impl SettingsPage {
    /// « Économie de données » : trois tuiles.
    pub(super) fn data_saver(&self, cx: &mut Context<Self>) -> AnyElement {
        let value = match device::get(DATA_SAVER_KEY, cx).as_deref() {
            Some("on") => "on",
            Some("off") => "off",
            _ => "auto",
        };
        let tile = |id: &'static str, icon: Icon, label: String, hint: String| ChoiceTile {
            id,
            label: label.into(),
            hint: Some(hint.into()),
            icon: Some(icon),
            preview: None,
        };
        let tiles = vec![
            tile(
                "auto",
                Icon::Gauge,
                t!("downloads:saverModeAuto"),
                t!("downloads:saverModeAutoHint"),
            ),
            tile(
                "on",
                Icon::WifiSlash,
                t!("downloads:saverModeOn"),
                t!("downloads:saverModeOnHint"),
            ),
            tile(
                "off",
                Icon::WifiHigh,
                t!("downloads:saverModeOff"),
                t!("downloads:saverModeOffHint"),
            ),
        ];
        let page = cx.entity().downgrade();
        choice_tiles("dataSaver", value, tiles, move |id| {
            let page = page.clone();
            Box::new(move |_, _, cx| {
                device::set(DATA_SAVER_KEY, id, cx);
                page.update(cx, |_, cx| cx.notify()).ok();
            })
        })
        .into_any_element()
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
        segmented("trailerPreviewDelay", &current, segments, move |id| {
            let page = page.clone();
            Box::new(move |_, _, cx| {
                device::set(PREVIEW_DELAY_KEY, id, cx);
                page.update(cx, |_, cx| cx.notify()).ok();
            })
        })
        .into_any_element()
    }
}
