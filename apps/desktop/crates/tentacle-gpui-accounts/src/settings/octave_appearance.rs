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
use super::page::SettingsPage;
use super::segmented::{Segment, segmented};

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
    pub(super) fn octave_appearance(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let p = theme::palette();
        let segments = THEMES
            .iter()
            .map(|(id, label)| Segment {
                id,
                label: t!(label).into(),
            })
            .collect();
        let page = cx.entity().downgrade();
        let themes = segmented("octaveTheme", chosen_theme(cx), segments, move |id| {
            let page = page.clone();
            Box::new(move |_, _, cx| {
                device::set(THEME_KEY, id, cx);
                page.update(cx, |_, cx| cx.notify()).ok();
            })
        });
        let glass_row = glass::capable().then(|| {
            let on = octave_glass_on(cx);
            let flips = self.flips.get("octaveGlass").copied().unwrap_or(0);
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .text_size(px(14.0))
                .text_color(p.text_primary)
                .child(t!("octaveShell:appearance.glass"))
                .child(toggle_switch(
                    "settings.octaveGlass",
                    on,
                    flips,
                    Box::new(cx.listener(move |page, _, _, cx| {
                        *page.flips.entry("octaveGlass").or_default() += 1;
                        glass::set_octave_setting(!on, cx);
                        cx.notify();
                    })),
                ))
        });
        // « Ouvrir les réglages d'Octave » : une ligne entière, son chevron à droite.
        let open = div()
            .id("settings.octave.open")
            .relative()
            .children(bench::probe("settings.octave.open"))
            .flex()
            .items_center()
            .justify_between()
            .mt(px(4.0))
            .pt(px(14.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .cursor_pointer()
            .text_size(px(14.0))
            .text_color(p.text_primary)
            .child(t!("octaveShell:settings.open"))
            .child(icon(Icon::CaretRight, px(16.0), p.text_tertiary))
            .on_click(|_, _, cx| route::navigate("/octave/settings", cx));
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                // `inline-grid w-fit` : le segmenté à sa largeur, jamais étiré.
                .child(div().flex().child(themes))
                .children(glass_row)
                .child(open)
                .into_any_element(),
        )
    }
}
