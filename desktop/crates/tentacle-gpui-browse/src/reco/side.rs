//! « OU BIEN » — `SpotlightAlternatives.tsx` : la une et ses suivantes, à portée d'un clic. Un clic
//! met le titre à la une (le fond et le texte changent, rien d'autre). Montrée dès deux titres ;
//! voile sombre posé sur l'image (sans flou : derrière 0,72 d'alpha, il ne se verrait pas).
use gpui::{Div, SharedString, div, prelude::*, px, size};
use tentacle_client::RecoSpotlightItem;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, i18n};

/// `--scrim-media-rgb` (le noir des voiles posés sur une image).
fn scrim(alpha: f32) -> gpui::Rgba {
    theme::hex_alpha(0x000000, alpha)
}

/// La liste ; `selected` : la clé à la une ; `on_pick` : met un titre à la une.
pub fn alternatives(
    choices: &[RecoSpotlightItem],
    selected: &str,
    on_pick: impl Fn(String, &mut gpui::App) + Clone + 'static,
) -> Option<Div> {
    if choices.len() < 2 {
        return None;
    }
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let brand = p.brand;
    let rows = choices.iter().map(|item| {
        let chosen = item.key == selected;
        let name = SharedString::from(format!("reco.spotlight.pick.{}", item.key));
        let key = item.key.clone();
        let pick = on_pick.clone();
        let row = div()
            .id(name.clone())
            .children(bench::probe(name))
            .flex()
            .items_center()
            .gap(px(12.0))
            .p(px(6.0))
            .rounded(px(12.0))
            .cursor_pointer()
            .on_click(move |_, _, cx| pick(key.clone(), cx))
            .child(
                div()
                    .flex_none()
                    .w(px(112.0))
                    .h(px(63.0))
                    .rounded(px(10.0))
                    .bg(scrim(0.6))
                    .child(
                        ImageBox::new(
                            SharedString::from(format!("spotlight-thumb-{}", item.key)),
                            item.thumb_url.clone(),
                        )
                        .display_size(size(px(112.0), px(63.0)))
                        .rounded(px(10.0)),
                    ),
            )
            .child(
                div()
                    .min_w_0()
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.on_media_primary)
                    .line_clamp(1)
                    .text_ellipsis()
                    .child(item.title.clone()),
            );
        if chosen {
            // `bg-[rgba(var(--brand-rgb),0.28)] ring-1 ring-[rgba(var(--brand-rgb),0.7)]`.
            row.bg(gpui::Rgba { a: 0.28, ..brand }).shadow(vec![gpui::BoxShadow {
                color: gpui::Rgba { a: 0.7, ..brand }.into(),
                offset: gpui::point(px(0.0), px(0.0)),
                blur_radius: px(0.0),
                spread_radius: px(1.0),
                inset: true,
            }])
        } else {
            row.hover(|style| style.bg(scrim(0.55)))
        }
    });
    Some(
        div()
            .flex_none()
            .w(px(320.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .p(px(10.0))
            .rounded(px(16.0))
            .bg(scrim(0.72))
            .border_1()
            .border_color(theme::hex_alpha(0xFFFFFF, 0.1))
            .child(
                div()
                    .mb(px(2.0))
                    .px(px(6.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.on_media_secondary)
                    .child(i18n::tr("reco:spotlightAlternatives")),
            )
            .children(rows),
    )
}
