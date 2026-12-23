//! Apparence › « Octave » (`OctaveAppearanceFields.tsx` + le lien « Ouvrir les réglages d'Octave »,
//! REC-15) : le thème d'Octave (`tentacle_octave_theme` : `same` — comme Tentacle, le défaut —,
//! `light`, `dark` ; clé d'appareil qui ne se renomme jamais), « Liquid Glass dans Octave » là où le
//! verre natif existe, puis la page des réglages d'Octave. Octave lit son thème en paraissant.
use gpui::{
    AnyElement, App, Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    px,
};
use tentacle_gpui_kit::glass::setting as glass;
use tentacle_gpui_kit::{Icon, bench, device, icon, route, t, theme};

use super::controls::toggle_switch;
use super::line::{line, lines};
use super::page::SettingsPage;
use super::segmented::{segmented, segments};

/// `OCTAVE_THEME_KEY` d'Octave (`shell/appearance.rs`).
const THEME_KEY: &str = "tentacle_octave_theme";
const THEMES: [(&str, &str); 3] = [
    ("same", "octaveShell:appearance.themeSame"),
    ("light", "octaveShell:appearance.themeLight"),
    ("dark", "octaveShell:appearance.themeDark"),
];

fn chosen_theme(cx: &App) -> &'static str {
    let raw = device::get(THEME_KEY, cx);
    THEMES
        .iter()
        .map(|(id, _)| *id)
        .find(|id| raw.as_deref() == Some(*id))
        .unwrap_or("same")
}

/// Le verre d'Octave : son propre choix, sinon celui de Tentacle (`octaveLiquidGlassOf`).
fn octave_glass_on(cx: &App) -> bool {
    match device::get(glass::OCTAVE_KEY, cx).as_deref() {
        Some("true") => true,
        Some("false") => false,
        _ => glass::setting_on(cx),
    }
}

impl SettingsPage {
    /// Le thème d'Octave, à droite de sa ligne.
    pub(super) fn octave_theme(&self, cx: &mut Context<Self>) -> AnyElement {
        let page = cx.entity().downgrade();
        let words = THEMES.map(|(id, label)| (id, t!(label)));
        segmented("octaveTheme", chosen_theme(cx), segments(words), move |id, _, cx| {
            device::set(THEME_KEY, id, cx);
            page.update(cx, |_, cx| cx.notify()).ok();
        })
        .into_any_element()
    }

    /// Dessous : son verre (là où il existe), puis la page de ses réglages.
    pub(super) fn octave_appearance(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let glass_row = glass::capable().then(|| {
            let on = octave_glass_on(cx);
            let toggle = toggle_switch(
                "settings.octaveGlass",
                on,
                0,
                cx.listener(move |_, _, _, cx| {
                    glass::set_octave_setting(!on, cx);
                    cx.notify();
                }),
            );
            line(
                t!("octaveShell:appearance.glass"),
                None,
                Some(toggle.into_any_element()),
            )
            .into_any_element()
        });
        // « Ouvrir les réglages d'Octave » : une ligne entière, son chevron à droite.
        let chevron = icon(Icon::CaretRight, px(16.0), p.text_tertiary).into_any_element();
        let open = div()
            .id("settings.octave.open")
            .relative()
            .children(bench::probe("settings.octave.open"))
            .cursor_pointer()
            .child(line(t!("octaveShell:settings.open"), None, Some(chevron)))
            .on_click(|_, _, cx| route::navigate("/octave/settings", cx))
            .into_any_element();
        lines(glass_row.into_iter().chain([open]))
            .border_t_1()
            .border_color(p.border_subtle)
            .into_any_element()
    }
}
