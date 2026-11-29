//! La page « Aide » (`/support`, `Support.tsx`) : l'en-tête (Retour, « Aide »), les guides, puis
//! le tableau de SES propres tickets. Serveur seulement (`community.tickets`).
use gpui::{AnyView, App, AppContext, Context, IntoElement, ParentElement, Render, Styled, Window, div, px};
use tentacle_gpui_kit::{bench, page, t, theme};

use crate::{kit, tickets};

pub struct SupportPage {
    board: AnyView,
    scroll: gpui::ScrollHandle,
}

pub fn page(window: &mut Window, cx: &mut App) -> AnyView {
    let board = tickets::board(false, window, cx);
    cx.new(|cx| SupportPage {
        board,
        scroll: page::scroll(cx),
    })
    .into()
}

/// « Guides » (`HelpGuides.tsx`) : la tuile du guide des bandes-annonces (`ui-tile p-4`, 576 au
/// plus), sa vignette `--surface-4`, son titre (15 / 600), sa phrase, le chevron ; vers `/help/trailers`.
fn guides() -> gpui::Div {
    use gpui::{FontWeight, StatefulInteractiveElement};
    let p = theme::palette();
    let tile = tentacle_gpui_kit::components::tile("support-guide-trailers", false)
        .mt(px(12.0))
        .max_w(px(576.0))
        .flex()
        .items_center()
        .gap(px(16.0))
        .p(px(16.0))
        .cursor_pointer()
        .child(
            div()
                .size(px(40.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_LG)
                .bg(p.surface_4)
                .child(tentacle_gpui_kit::icon(
                    tentacle_gpui_kit::Icon::FilmStrip,
                    px(20.0),
                    p.text_secondary,
                )),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(22.5))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(t!("trailerHelp:helpEntryTitle")),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_secondary)
                        .child(t!("trailerHelp:helpEntryBody")),
                ),
        )
        .child(tentacle_gpui_kit::icon(
            tentacle_gpui_kit::Icon::CaretRight,
            px(18.0),
            p.text_tertiary,
        ))
        .on_click(|_, _, cx: &mut App| tentacle_gpui_kit::route::navigate("/help/trailers", cx));
    div()
        .mb(px(40.0))
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(20.0))
                .line_height(px(24.0))
                .font_weight(FontWeight(650.0))
                .text_color(p.text_primary)
                .child(t!("trailerHelp:helpGuidesTitle")),
        )
        .child(tile)
}

impl Render for SupportPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use gpui::{InteractiveElement, StatefulInteractiveElement};
        div()
            .id("support-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(bench::probe("support.page"))
            .child(
                div()
                    .pt(theme::TOPNAV_HEIGHT + px(24.0))
                    .px(px(48.0))
                    .pb(px(64.0))
                    .child(kit::Header::new(t!("nav:help")).render())
                    .child(guides())
                    .child(self.board.clone()),
            )
    }
}
