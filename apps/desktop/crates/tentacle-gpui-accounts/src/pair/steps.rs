//! LES TROIS TEMPS, en tête de la page : où trouver le code, où le taper, ce qui se passe ensuite. Celui où l'on
//! est porte la couleur vive ; ceux d'avant sont cochés.
use gpui::{Div, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{t, theme};

/// Quel appareil demande, et comment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Way {
    /// La connexion rapide du serveur Tentacle : tout appareil, et l'on confirme.
    Rapid,
    /// L'autre sens : le code est montré ici, un téléphone le lit, et l'on confirme.
    Invite,
    /// Celle de Jellyfin, en direct : tout appareil, le code suffit.
    Direct,
    /// Un serveur d'avant : une TV seulement.
    Tv,
}

/// Où l'on en est.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum At {
    Code,
    Confirm,
    Done,
}

fn words(way: Way) -> [&'static str; 3] {
    match way {
        Way::Rapid => ["mue:connect.openRapid", "mue:connect.type", "mue:connect.check"],
        Way::Invite => ["mue:connect.openPhone", "mue:connect.aim", "mue:connect.checkPhone"],
        Way::Direct => ["mue:connect.openDirect", "mue:connect.type", "mue:connect.connects"],
        Way::Tv => ["mue:connect.openTv", "mue:connect.type", "mue:connect.connectsTv"],
    }
}

/// Le rang du temps en cours (0 : le premier) ; trois : tout est fait. PUR, testé.
fn current(at: At) -> usize {
    match at {
        At::Code => 1,
        At::Confirm => 2,
        At::Done => 3,
    }
}

pub(super) fn steps(way: Way, at: At) -> Div {
    let p = theme::palette();
    let now = current(at);
    let mut row = div().flex().flex_wrap().gap(px(14.0));
    for (index, words) in words(way).into_iter().enumerate() {
        let (here, past) = (index == now, index < now && (index > 0 || at != At::Code));
        let number = div()
            .size(px(28.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .text_size(px(14.0))
            .font_weight(theme::WEIGHT_BOLD)
            .map(|round| {
                if here {
                    round.bg(theme::cta_brand_gradient()).text_color(p.cta_brand_fg)
                } else {
                    round.bg(p.fill_soft).text_color(p.text_secondary)
                }
            });
        let number = if past {
            number.child(icon(Icon::Check, px(15.0), p.status_success_fg))
        } else {
            number.child(SharedString::from((index + 1).to_string()))
        };
        row = row.child(
            div()
                .flex_1()
                .min_w(px(210.0))
                .flex()
                .items_center()
                .gap(px(12.0))
                .p(px(14.0))
                .rounded(px(18.0))
                .bg(if here { p.fill_soft } else { p.fill_subtle })
                .child(number)
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_size(px(15.0))
                        .line_height(px(21.0))
                        .text_color(if here { p.text_primary } else { p.text_secondary })
                        .child(t!(words)),
                ),
        );
    }
    row
}

#[cfg(test)]
mod tests {
    use super::{At, current};

    #[test]
    fn the_page_opens_on_the_code_and_ends_past_the_last_step() {
        assert_eq!([At::Code, At::Confirm, At::Done].map(current), [1, 2, 3]);
    }
}
