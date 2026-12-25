//! Apparence › Thème › « Taille des cartes » (`HomeLayoutGroups.tsx`) : trois segments
//! (compacte, normale, large), réglage du COMPTE dans le document `home-layout` (`cardDensity`), porté par
//! toute l'app au clic (`cards::density`) — et une rangée à l'essai, à moitié de sa taille dans CETTE fenêtre.
use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px, size};
use serde_json::Value;
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::cards::{CardShape, CardSize, density, sizes};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::rail;
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme;

use super::page::SettingsPage;
use super::segmented::{segmented, segments};

/// L'échelle de l'essai.
const SCALE: f32 = 0.5;

impl SettingsPage {
    pub(super) fn card_density(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        // Lu : le réglage peut s'écrire. Sa valeur est celle que l'app porte.
        self.docs.layout.get()?;
        let page = cx.entity().downgrade();
        let words = [
            ("compact", t!("preferences:persoDensityCompact")),
            ("normal", t!("preferences:persoDensityNormal")),
            ("large", t!("preferences:persoDensityLarge")),
        ];
        let choice = segmented(
            "cardDensity",
            density::current().density(),
            segments(words),
            move |id, _, cx| {
                // Toute l'app tout de suite ; le compte ensuite.
                density::choose(CardSize::from_density(id), cx);
                page.update(cx, |page, cx| page.write_layout("cardDensity", Value::from(id), cx))
                    .ok();
            },
        );
        Some(choice.into_any_element())
    }

    /// Une rangée de l'accueil en petit : le nombre et la taille de ses affiches y sont ceux de cette fenêtre.
    pub(super) fn card_size_preview(&self, window: &Window) -> AnyElement {
        let p = theme::palette();
        let posters = self.docs.showcase.get().cloned().unwrap_or_default();
        let width = rail::card_width(CardShape::Poster, window);
        let gap = sizes::ROW_GAP;
        let room = f32::from(rail::page_width(window) - rail::GUTTER_LEFT - rail::GUTTER_RIGHT);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let count = ((room + gap) / (width + gap)).ceil().max(1.0) as usize;
        let (small, tall) = (width * SCALE, width * SCALE * 1.5);
        let cards = (0..count).map(|index| {
            let poster = (!posters.is_empty()).then(|| posters[index % posters.len()].url.clone());
            div()
                .flex_none()
                .w(px(small))
                .h(px(tall))
                .rounded(px(7.0))
                .overflow_hidden()
                .bg(p.surface_2)
                .children(poster.map(|url| {
                    ImageBox::new(SharedString::from(format!("settings-card-size-{index}")), Some(url))
                        .display_size(size(px(small), px(tall)))
                        .rounded(px(7.0))
                }))
        });
        div()
            .relative()
            .children(bench::probe("settings.cardSizePreview"))
            .w_full()
            .max_w(px(room * SCALE))
            .overflow_hidden()
            .flex()
            .gap(px(gap * SCALE))
            .children(cards)
            .into_any_element()
    }
}
