//! La bascule « Mode hors ligne » de l'écran des transferts (`OfflineModeToggle.tsx`, REC-4) : s'y
//! mettre AVANT de prendre le train, depuis l'écran qui porte ce qu'on a gardé. Même règle que la
//! pastille : le mode MANUEL du moteur (`tentacle_offline_manual`). Hors ligne SUBI (serveur
//! injoignable) : allumée, et désactivée — repasser en ligne n'est pas en notre pouvoir.
use gpui::{App, Div, div, prelude::*, px};
use tentacle_gpui_kit::components::Switch;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, connectivity, i18n, icon};

/// La carte (`ui-panel` : `--surface-1`, 20 × 16 de marge), son rond, ses mots, l'interrupteur.
pub fn mode_card(cx: &App) -> Div {
    let p = theme::palette();
    let manual = connectivity::manual(cx);
    let forced = connectivity::auto_episode(cx).is_some();
    let on = manual || forced;
    let (disc, ink) = if on {
        (p.status_warning_bg, p.status_warning_fg)
    } else {
        (p.fill_soft, p.text_secondary)
    };
    let hint = if forced {
        "downloads:offlineAutoHint"
    } else if on {
        "downloads:offlineModeOnHint"
    } else {
        "downloads:offlineModeOffHint"
    };
    div()
        .relative()
        .children(bench::probe("downloads.offline-mode"))
        .flex()
        .items_center()
        .gap(px(14.0))
        .px(px(20.0))
        .py(px(16.0))
        .rounded(px(20.0))
        .bg(p.surface_1)
        .shadow(theme::box_shadow(theme::shadows().shadow_edge))
        .child(
            div()
                .size(px(36.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(disc)
                // Écart : CEF passe l'icône en PLEIN quand le mode est posé ; le kit n'a pas encore
                // `wifi_slash-fill` (reste d'`ecrans`).
                .child(icon(Icon::WifiSlash, px(18.0), ink)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(i18n::tr("downloads:offlineModeLabel")),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .line_height(px(18.0))
                        .text_color(p.text_secondary)
                        .child(i18n::tr(hint)),
                ),
        )
        .child(
            Switch::new("downloads.offline-mode.switch", on)
                .disabled(forced)
                .on_change(move |next, _, cx| connectivity::set_manual(next, cx)),
        )
}
