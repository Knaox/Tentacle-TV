//! Accueil et découverte › « Taille des cartes » (`HomeLayoutGroups.tsx`) : trois segments
//! (compacte, normale, grande), réglage du COMPTE dans le document `home-layout` (`cardDensity`).
use gpui::{AnyElement, Context, IntoElement};
use serde_json::Value;
use tentacle_gpui_kit::t;

use super::page::SettingsPage;
use super::segmented::{Segment, segmented};

impl SettingsPage {
    pub(super) fn card_density(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let layout = self.docs.layout.get()?;
        let value = layout["cardDensity"].as_str().unwrap_or("normal").to_owned();
        let segments = vec![
            Segment {
                id: "compact",
                label: t!("preferences:persoDensityCompact").into(),
            },
            Segment {
                id: "normal",
                label: t!("preferences:persoDensityNormal").into(),
            },
            Segment {
                id: "large",
                label: t!("preferences:persoDensityLarge").into(),
            },
        ];
        let page = cx.entity().downgrade();
        Some(
            segmented("cardDensity", &value, segments, move |id| {
                let page = page.clone();
                Box::new(move |_, _, cx| {
                    page.update(cx, |page, cx| page.write_layout("cardDensity", Value::from(id), cx))
                        .ok();
                })
            })
            .into_any_element(),
        )
    }
}
