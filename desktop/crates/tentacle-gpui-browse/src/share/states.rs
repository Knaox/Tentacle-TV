//! Les ÉTATS d'un partage — `ShareStates.tsx` du web : le chargement (l'en-tête et la carte, puis
//! des blocs neutres), la liste vide, et l'erreur (lien révoqué, mal copié, serveur muet : la même
//! erreur, une reprise et une sortie). `unavailable` : le lien existe mais son auteur n'a plus le
//! droit « Partage public » (403 `share_unavailable`) — il reviendra.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_gpui_kit::components::{self, Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use super::SharePage;

pub fn skeleton(width: f32) -> Div {
    let block = |id: &'static str, w: f32, h: f32, radius| components::skeleton(id, px(w), px(h), radius);
    div()
        .pt(px(8.0))
        .child(block("share-wait-kicker", 128.0, 24.0, theme::RADIUS_PILL))
        .child(
            div()
                .mt(px(16.0))
                .child(block("share-wait-title", width * 0.6, 40.0, theme::RADIUS_XL)),
        )
        .child(
            div()
                .mt(px(16.0))
                .child(block("share-wait-summary", width * 0.4, 16.0, theme::RADIUS_PILL)),
        )
        .child(
            div()
                .mt(px(40.0))
                .child(block("share-wait-1", width, 176.0, theme::RADIUS_2XL)),
        )
        .child(
            div()
                .mt(px(16.0))
                .child(block("share-wait-2", width, 112.0, theme::RADIUS_2XL)),
        )
}

/// L'emblème des états : un aplat au dégradé de marque.
fn emblem(which: Icon) -> Div {
    div()
        .mb(px(24.0))
        .size(px(80.0))
        .rounded(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::cta_brand_gradient())
        .child(icon(which, px(34.0), theme::hex(0xFFFFFF)))
}

fn centered(which: Icon, title: String, lead: String) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .items_center()
        .px(px(24.0))
        .py(px(80.0))
        .child(emblem(which))
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(24.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(p.text_primary)
                .child(title),
        )
        .child(
            div()
                .mt(px(12.0))
                .max_w(px(448.0))
                .text_center()
                .text_size(px(15.0))
                .line_height(px(24.0))
                .text_color(p.text_tertiary)
                .child(lead),
        )
}

/// La liste existe mais ne contient rien : on le dit, sans promettre d'action.
pub fn empty(owner: &str) -> Div {
    centered(
        Icon::Queue,
        t!("share:emptyTitle"),
        i18n::tr_with("share:emptyLead", &[("name", owner.to_owned())]),
    )
}

/// L'erreur : « Réessayer » et « Aller à l'accueil » (le bureau a toujours une session).
pub fn error(unavailable: bool, cx: &mut Context<SharePage>) -> Div {
    let (title, lead) = if unavailable {
        ("share:unavailableTitle", "share:unavailableLead")
    } else {
        ("share:errorTitle", "share:errorLead")
    };
    centered(Icon::LinkBreak, i18n::tr(title), i18n::tr(lead))
        .min_h(px(480.0))
        .justify_center()
        .child(
            div()
                .mt(px(32.0))
                .flex()
                .gap(px(12.0))
                .child(
                    Button::new("share-retry", t!("share:retry"))
                        .variant(ButtonVariant::Solid)
                        .on_click(cx.listener(|page, _, _, cx| page.retry(cx))),
                )
                .child(
                    Button::new("share-home", t!("share:goHome"))
                        .variant(ButtonVariant::Soft)
                        .on_click(|_, _, cx| route::navigate("/", cx)),
                ),
        )
}

/// Un lien de STATISTIQUES : sa page n'est pas encore au bureau — on le dit, et ses propres
/// statistiques sont à un clic (`memberLeadStats`).
pub fn stats_elsewhere() -> Div {
    centered(Icon::ChartBar, t!("share:memberTitle"), t!("share:memberLeadStats")).child(
        div().mt(px(32.0)).child(
            Button::new("share-own-stats", t!("nav:stats"))
                .variant(ButtonVariant::Solid)
                .on_click(|_, _, cx| route::navigate("/stats", cx)),
        ),
    )
}
