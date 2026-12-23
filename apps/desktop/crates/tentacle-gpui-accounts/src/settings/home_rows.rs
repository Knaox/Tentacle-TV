//! Apparence › Thème › « Taille des cartes » (`HomeLayoutGroups.tsx`) : trois segments
//! (compacte, normale, grande), réglage du COMPTE dans le document `home-layout` (`cardDensity`).
use gpui::{AnyElement, Context, IntoElement};
use serde_json::Value;
use tentacle_gpui_kit::t;

use super::page::SettingsPage;
use super::segmented::{segmented, segments};

impl SettingsPage {
    pub(super) fn card_density(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let layout = self.docs.layout.get()?;
        let value = layout["cardDensity"].as_str().unwrap_or("normal").to_owned();
        let page = cx.entity().downgrade();
        let words = [
            ("compact", t!("preferences:persoDensityCompact")),
            ("normal", t!("preferences:persoDensityNormal")),
            ("large", t!("preferences:persoDensityLarge")),
        ];
        let choice = segmented("cardDensity", &value, segments(words), move |id, _, cx| {
            page.update(cx, |page, cx| page.write_layout("cardDensity", Value::from(id), cx))
                .ok();
        });
        Some(choice.into_any_element())
    }
}
