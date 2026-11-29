//! L'aperçu du pays choisi (`RegionPreview`) : ses premières plateformes (logo TMDB de 36, sinon
//! l'initiale ; « +N » au-delà), lues par le moteur (`admin.regionPreview`) quand TMDB couvre le
//! pays. L'aperçu du pays précédent reste, à demi-opacité, le temps que le suivant arrive.
use gpui::{Context, Div, FontWeight, ParentElement, SharedString, Styled, div, px, size};
use tentacle_client::{AdminAnswer, AdminIntent, AdminRegionPreview};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{engine, t, theme};

use super::MetadataPage;

const LOGO: f32 = 36.0;

impl MetadataPage {
    /// Le pays choisi, s'il a un aperçu à montrer : TMDB le couvre et y référence des plateformes.
    pub(super) fn wanted_region(&self, data: &tentacle_client::AdminMetadataPage) -> Option<String> {
        let draft = self.draft.clone().unwrap_or_else(|| data.watch_region.clone());
        let providers = data
            .countries
            .iter()
            .find(|option| option.code == draft)
            .and_then(|option| option.providers);
        (data.covered && providers.is_some_and(|count| count > 0)).then_some(draft)
    }

    /// Le pays dont l'aperçu est voulu (`None` : pas d'aperçu) ; la demande ne part qu'une fois.
    pub(super) fn want_preview(&mut self, region: Option<String>, cx: &mut Context<Self>) {
        let Some(region) = region else {
            return;
        };
        if self.preview_asked.as_deref() == Some(region.as_str()) {
            return;
        }
        self.preview_asked = Some(region.clone());
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = client.ask(AdminIntent::RegionPreview { region: region.clone() }).await;
            let _ = page.update(cx, |page, cx| {
                if let Ok(AdminAnswer::RegionPreview(preview)) = answer {
                    page.preview = Some((region, preview));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(super) fn preview_block(&self, wanted: Option<&str>) -> Option<Div> {
        let p = theme::palette();
        let (region, preview): &(String, AdminRegionPreview) = self.preview.as_ref()?;
        if preview.shown.is_empty() || wanted.is_none() {
            return None;
        }
        let stale = wanted != Some(region.as_str());
        let logos = preview.shown.iter().map(|platform| {
            let tile = div()
                .size(px(LOGO))
                .flex_shrink_0()
                .rounded(theme::RADIUS_SM)
                .overflow_hidden();
            match &platform.logo_url {
                Some(url) => tile.child(
                    ImageBox::new(SharedString::from(url.clone()), Some(url.clone()))
                        .display_size(size(px(LOGO), px(LOGO)))
                        .rounded(theme::RADIUS_SM)
                        .placeholder(Placeholder::None),
                ),
                None => tile
                    .bg(p.fill_soft)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(12.0))
                    .font_weight(FontWeight::BOLD)
                    .text_color(p.text_tertiary)
                    .child(platform.name.chars().next().map(String::from).unwrap_or_default()),
            }
        });
        Some(
            div()
                .opacity(if stale { 0.5 } else { 1.0 })
                .child(
                    div()
                        .mb(px(8.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_tertiary)
                        .child(t!("adminMetadata:regionPreview")),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(px(8.0))
                        .children(logos)
                        .children((preview.more > 0).then(|| {
                            div()
                                .px(px(4.0))
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(t!("adminMetadata:regionPreviewMore", count = preview.more))
                        })),
                ),
        )
    }
}
