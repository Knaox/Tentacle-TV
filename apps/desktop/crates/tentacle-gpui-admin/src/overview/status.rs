//! L'état du serveur en UNE ligne (`AttentionStatus.tsx`) : « Tout fonctionne », ou « 1 point à
//! régler · 3 recommandations ». Icône ET mots : jamais la seule couleur.
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_client::AdminAttention;
use tentacle_gpui_kit::{Icon, icon, t, theme};

pub fn render(attention: &AdminAttention, services_failed: bool) -> Div {
    let p = theme::palette();
    let blocking = attention.blocking.len();
    let recommendations = attention.recommendations.len();
    let (fill, ink, glyph, main, extra) = if !attention.settled {
        (
            p.fill_subtle,
            p.text_secondary,
            Icon::CircleNotch,
            t!("adminOverview:statusChecking"),
            None,
        )
    } else if blocking > 0 {
        let extra = (recommendations > 0).then(|| t!("adminOverview:statusRecommendations", count = recommendations));
        (
            p.status_error_bg,
            p.status_error_fg,
            Icon::WarningOctagon,
            t!("adminOverview:statusBlocking", count = blocking),
            extra,
        )
    } else if recommendations > 0 {
        (
            p.accent_soft,
            p.accent,
            Icon::Lightbulb,
            t!("adminOverview:statusRecommendations", count = recommendations),
            None,
        )
    } else if services_failed {
        (
            p.fill_subtle,
            p.text_secondary,
            Icon::Question,
            t!("adminOverview:statusUnknown"),
            None,
        )
    } else {
        (
            p.status_success_bg,
            p.status_success_fg,
            Icon::CheckCircle,
            t!("adminOverview:statusAllGood"),
            None,
        )
    };
    div().flex().child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(8.0))
            .gap_y(px(4.0))
            .rounded(theme::RADIUS_PILL)
            .px(px(14.0))
            .py(px(6.0))
            .bg(fill)
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(ink)
            .child(icon(glyph, px(16.0), ink))
            .child(div().font_weight(FontWeight::SEMIBOLD).child(main))
            .when_some(extra, |line, extra| line.child("·").child(extra)),
    )
}
