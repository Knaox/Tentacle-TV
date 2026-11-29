//! Les actions d'une diapositive « POUR VOUS » de la bannière (`RecoHeroContent.tsx`, modes `reco*`
//! du bandeau principal) : « Voir la fiche » au dégradé de marque (`.hero-cta-primary`, `--elev-2`,
//! `px-6`, gras), puis « Ne plus me proposer » (`rounded-full`, filet `--on-media-muted`, encre à
//! 42 %, 62 % au survol, `px-4 py-2 text-sm`). Pas de « Lecture » : la référence n'en a pas.
use gpui::{App, Div, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::{bench, i18n, motion};

use super::actions::{Click, HeroAction, hover_level, pill};

pub fn reco_actions(on: impl Fn(HeroAction) -> Click, window: &mut Window, cx: &mut App) -> Div {
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let (level, track) = hover_level("hero.reco.open", window, cx);
    let open = pill("hero.reco.open", on(HeroAction::Details), window, cx)
        .on_hover(move |hovered, window, cx| track(hovered, window, cx))
        .px(px(24.0))
        .font_weight(WEIGHT_BOLD)
        .text_color(p.cta_brand_fg)
        .bg(theme::cta_brand_gradient())
        .shadow(theme::elev_2())
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded(theme::RADIUS_PILL)
                .bg(theme::hex_alpha(0x000000, 0.1 * level)),
        )
        .child(i18n::tr("reco:heroOpenDetail"));
    let (dismiss_level, dismiss_track) = hover_level("hero.reco.dismiss", window, cx);
    let dismiss = div()
        .id("hero.reco.dismiss")
        .relative()
        .children(bench::probe("hero.reco.dismiss"))
        .flex()
        .items_center()
        .px(px(16.0))
        .py(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .border_1()
        .border_color(p.on_media_muted)
        .bg(theme::scrim_media(motion::mix(0.42, 0.62, dismiss_level)))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(p.on_media_primary)
        .cursor_pointer()
        .on_hover(move |hovered, window, cx| dismiss_track(hovered, window, cx))
        .on_click(on(HeroAction::Dismiss))
        .child(i18n::tr("reco:dismissAction"));
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(open)
        .child(dismiss)
}
