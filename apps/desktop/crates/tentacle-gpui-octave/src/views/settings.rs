//! Les réglages d'Octave — `settings/OctaveSettingsView.tsx` : « Octave », « Réglages d'Octave »,
//! puis la section « Apparence » (l'apparence propre d'Octave : comme Tentacle, clair, sombre ;
//! appliquée tout de suite, gardée sur l'appareil), « Transition douce » (`settings_crossfade`). La tenue à jour
//! des playlists gardées et les réglages partagés avec Tentacle (langue, profils, démarrage, transferts) :
//! rapport.

use gpui::{AnyElement, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{device, t};

use crate::components::{display, eyebrow};
use crate::shell::appearance::{self, OCTAVE_THEME_KEY};

pub struct SettingsView {
    /// Un réglage changé hors de la vue (la transition douce, le verre) : elle se redessine.
    _poke: gpui::Subscription,
}

impl SettingsView {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            _poke: crate::components::fade::observe(cx),
        }
    }
}

/// `SegmentedChoice` (`.ctl-segmented` : pilule `--surface-2`, 3 px ; `.ctl-segment` : 34 px, 13 px,
/// 600, la choisie sur `--surface-4`, le survol d'une autre sous `--fill-soft`).
fn segmented(current: &str, options: [(&'static str, String); 3], cx: &mut Context<SettingsView>) -> AnyElement {
    let p = theme::palette();
    let segments = options.into_iter().map(|(value, label)| {
        let chosen = current == value;
        let segment = div()
            .id(SharedString::from(format!("octave-theme-{value}")))
            .flex()
            .min_h(px(34.0))
            .items_center()
            .justify_center()
            .px_3()
            .rounded_full()
            .text_size(px(13.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .cursor_pointer();
        let segment = if chosen {
            segment.bg(p.surface_4).text_color(p.text_primary)
        } else {
            segment
                .text_color(p.text_secondary)
                .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
        };
        segment.child(label).on_click(cx.listener(move |_, _, _, cx| {
            device::set(OCTAVE_THEME_KEY, value, cx);
            if value == "same" {
                appearance::leave(cx);
            } else {
                appearance::enter(cx);
            }
            cx.notify();
        }))
    });
    div()
        .flex()
        .w_auto()
        .gap(px(2.0))
        .rounded_full()
        .bg(p.surface_2)
        .p(px(3.0))
        .children(segments)
        .into_any_element()
}

/// `ScopeBadge scope="octave"` (`.chip` : 24 de haut, 8 de marge, rayon 6, 12 / 600, 5 d'écart ; ♪ de 13,
/// gras) : « Octave seulement ».
/// La pastille de portée (`ScopeBadge`) : « octave » (la note), « account », « device ».
fn scope_badge(scope: &'static str) -> gpui::Stateful<gpui::Div> {
    let p = theme::palette();
    let glyph = match scope {
        "account" => tentacle_gpui_kit::icons::Icon::CloudBold,
        "device" => tentacle_gpui_kit::icons::Icon::MonitorBold,
        _ => tentacle_gpui_kit::icons::Icon::MusicNoteBold,
    };
    // Au survol, ce que la portée veut dire (`ScopeBadge` : `title={t(`scope.${scope}A11y`)}`, H-6).
    div()
        .id(scope)
        .title(t!(&format!("settingsMobile:scope.{scope}A11y")))
        .h(px(24.0))
        .px(px(8.0))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.0))
        .rounded(theme::RADIUS_SM)
        .bg(p.fill_soft)
        .text_color(p.text_secondary)
        .text_size(px(12.0))
        .line_height(px(12.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .whitespace_nowrap()
        .child(tentacle_gpui_kit::icons::icon(glyph, px(13.0), p.text_secondary))
        .child(t!(&format!("settingsMobile:scope.{scope}")))
}

/// « Liquid Glass dans Octave » (`OctaveAppearanceFields` : `SettingsRow` ✦ + interrupteur), seulement là
/// où le verre natif existe. Absent du stockage : allumé (`readOctaveLiquidGlass`).
fn glass_row(cx: &Context<SettingsView>) -> Option<AnyElement> {
    use tentacle_gpui_kit::glass::setting;
    if !setting::capable() {
        return None;
    }
    let p = theme::palette();
    let on = device::get(setting::OCTAVE_KEY, cx).is_none_or(|raw| raw == "true");
    let label = t!("octaveShell:appearance.glass");
    Some(
        div()
            // La rangée sous le bloc du thème, sans filet : c'est la dernière (`last`).
            .flex()
            .min_h(px(52.0))
            .items_center()
            .gap_2()
            .px_3()
            .py(px(10.0))
            .child(
                div()
                    .flex()
                    .w(px(22.0))
                    .flex_none()
                    .justify_center()
                    .child(tentacle_gpui_kit::icons::icon(
                        tentacle_gpui_kit::icons::Icon::Sparkle,
                        px(17.0),
                        p.text_secondary,
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_primary)
                    .child(label),
            )
            .child(
                tentacle_gpui_kit::components::Switch::new("octave-liquid-glass", on)
                    .on_change(|on, _, cx| setting::set_octave_setting(on, cx)),
            )
            .into_any_element(),
    )
}

/// `SettingsSection` (`@tentacle-tv/ui`) : le titre en capitales tertiaires et sa pastille de portée, la dalle
/// `rounded-panel bg-surface-1 shadow-edge`, la légende dessous.
fn settings_section(title: String, caption: String, body: impl IntoElement) -> gpui::Div {
    scoped_section(title, caption, "octave", body)
}

/// Une section ; `scope` : sa pastille (« octave », « account », « device ») ; une légende vide n'est pas posée.
pub(super) fn scoped_section(title: String, caption: String, scope: &'static str, body: impl IntoElement) -> gpui::Div {
    let p = theme::palette();
    div()
        .mb_6()
        .child(
            div()
                .mb_2()
                .px_1()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_tertiary)
                        .child(title.to_uppercase()),
                )
                .child(scope_badge(scope)),
        )
        .child(
            div()
                .rounded(theme::RADIUS_2XL)
                .bg(p.surface_1)
                .shadow(theme::box_shadow(theme::shadows().shadow_edge))
                .overflow_hidden()
                .child(body),
        )
        .when(!caption.is_empty(), |section| {
            section.child(
                div()
                    .mt_2()
                    .px_1()
                    .text_xs()
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(caption),
            )
        })
}

impl Render for SettingsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let current = device::get(OCTAVE_THEME_KEY, cx).unwrap_or_else(|| "same".to_owned());
        let options = [
            ("same", t!("octaveShell:appearance.themeSame")),
            ("light", t!("octaveShell:appearance.themeLight")),
            ("dark", t!("octaveShell:appearance.themeDark")),
        ];
        let choice = segmented(&current, options, cx);
        let autosync = super::settings_autosync::fields(cx);
        let continuous = super::settings_continuous::section(cx);
        // `SettingsSection` (`@tentacle-tv/ui`) : le titre en capitales tertiaires, la dalle `rounded-panel
        // bg-surface-1 shadow-edge`, la légende dessous.
        let section = div()
            .mb_6()
            .child(
                div()
                    .mb_2()
                    .px_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .text_size(px(11.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_tertiary)
                            .child(t!("octaveShell:settings.appearance").to_uppercase()),
                    )
                    .child(scope_badge("octave")),
            )
            .child(
                div()
                    .rounded(theme::RADIUS_2XL)
                    .bg(p.surface_1)
                    .shadow(theme::box_shadow(theme::shadows().shadow_edge))
                    .overflow_hidden()
                    .child(
                        div()
                            .p_5()
                            .child(
                                div()
                                    .mb_2()
                                    .text_sm()
                                    .line_height(px(20.0))
                                    .font_weight(WEIGHT_MEDIUM)
                                    .text_color(p.text_primary)
                                    .child(t!("octaveShell:appearance.theme")),
                            )
                            .child(div().flex().child(choice)),
                    )
                    .children(glass_row(cx)),
            )
            .child(
                div()
                    .mt_2()
                    .px_1()
                    .text_xs()
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(t!("octaveShell:appearance.caption")),
            );
        div().w_full().flex().justify_center().child(
            div()
                .w_full()
                .max_w(px(672.0))
                .px_8()
                .pb_10()
                .pt_8()
                .child(eyebrow(t!("octaveShell:settings.kicker")))
                .child(display(t!("octaveShell:settings.title"), 48.0).mt_2())
                .child(
                    div()
                        .mt_8()
                        .child(section)
                        .child(settings_section(
                            t!("octaveShell:crossfade.section"),
                            t!("octaveShell:crossfade.caption"),
                            super::settings_crossfade::fields(cx),
                        ))
                        .children(continuous)
                        .children(autosync.map(|fields| {
                            settings_section(
                                t!("musicOffline:autosync.section"),
                                t!("musicOffline:autosync.caption"),
                                fields,
                            )
                        }))
                        .child(super::settings_shared::shared(window, cx)),
                ),
        )
    }
}
