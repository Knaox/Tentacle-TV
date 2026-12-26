//! Apparence › « Votre thème » : les huit thèmes prêts, les quatre curseurs qui recolorent l'app SOUS LA
//! MAIN (montré pendant le geste, gardé au relâché), et le code à partager. Le thème est au profil,
//! gardé sur l'appareil (`theme::choice`).
use std::sync::OnceLock;

use gpui::{
    AnyElement, App, ClipboardItem, IntoElement, ParentElement, SharedString, Styled, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px, relative,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, Range, TitleSize, title, toast};
use tentacle_gpui_kit::theme::{self, Palette, Skin, SkinPalettes, ThemeMode, choice, live, themes};
use tentacle_gpui_kit::{Icon, bench, i18n, t};

use super::group::framed;

/// Une couleur vive presque grise n'a pas de teinte à montrer : lui en choisir une la réveille.
const WAKES_UNDER: f32 = 0.05;
const AWAKE: f32 = 0.15;

/// Le thème qu'une teinte vive choisie à la main donne. PUR.
fn with_key_hue(skin: Skin, hue: f32) -> Skin {
    let key_chroma = if skin.key_chroma < WAKES_UNDER {
        AWAKE
    } else {
        skin.key_chroma
    };
    Skin {
        key_hue: hue,
        key_chroma,
        ..skin
    }
}

/// Les couleurs d'un thème prêt, dans ce schéma : elles ne changent jamais, une fois suffit (un curseur
/// qu'on tire redessine les huit miniatures à chaque image).
fn colors_of(rank: usize, mode: ThemeMode) -> &'static Palette {
    static READY: [OnceLock<[Palette; 2]>; themes::READY.len()] = [const { OnceLock::new() }; themes::READY.len()];
    let both = READY[rank].get_or_init(|| {
        let skin = themes::READY[rank].skin;
        [skin.dark(), skin.light()]
    });
    &both[usize::from(mode == ThemeMode::Light)]
}

/// La miniature d'un thème : sa page, un bouton, deux lignes, sa pastille.
fn mini(rank: usize) -> gpui::Div {
    let p = colors_of(rank, theme::mode());
    let bar = |width: f32, height: f32, color: gpui::Rgba| {
        div()
            .h(px(height))
            .w(relative(width))
            .rounded(theme::RADIUS_PILL)
            .bg(color)
    };
    div()
        .relative()
        .h(px(86.0))
        .rounded(px(11.0))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(p.surface_3, 0.0),
            linear_color_stop(p.surface_0, 1.0),
        ))
        .p(px(9.0))
        .flex()
        .flex_col()
        .justify_end()
        .gap(px(5.0))
        .child(bar(0.62, 13.0, p.accent))
        .child(bar(0.8, 5.0, p.fill_medium))
        .child(bar(0.52, 5.0, p.fill_medium))
        .child(
            div()
                .absolute()
                .right(px(8.0))
                .top(px(8.0))
                .size(px(13.0))
                .rounded(theme::RADIUS_PILL)
                .bg(p.text_primary),
        )
}

fn ready(rank: usize, found: &'static themes::ReadyTheme, on: bool) -> impl IntoElement {
    let p = theme::palette();
    let ring = if on { p.accent } else { theme::hex_alpha(0, 0.0) };
    div()
        .id(SharedString::from(format!("settings-theme-{}", found.id)))
        .relative()
        .children(bench::probe(format!("settings.theme.{}", found.id)))
        .tab_index(0)
        .focus_visible(|style| style.border_color(theme::palette().border_focus))
        .min_w_0()
        .rounded(px(15.0))
        .border(px(2.5))
        .border_color(ring)
        .p(px(2.5))
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_subtle))
        .child(mini(rank))
        .child(
            div()
                .pt(px(7.0))
                .pb(px(4.0))
                .text_center()
                .truncate()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(i18n::tr(&format!("mue:theme.{}", found.id))),
        )
        .on_click(move |_, _, cx| choice::choose(found.skin, cx))
}

/// Un curseur : son nom, sa piste. `edit` : le thème que cette valeur donne.
fn slider(
    id: &'static str,
    label: String,
    range: Range,
    skin: Skin,
    edit: impl Fn(Skin, f32) -> Skin + Clone + 'static,
) -> impl IntoElement {
    let commit = edit.clone();
    div()
        .min_w_0()
        .child(
            div()
                .mb(px(8.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(theme::palette().text_primary)
                .child(label),
        )
        .child(
            div()
                .relative()
                .children(bench::probe(format!("settings.theme.{id}")))
                .child(
                    range
                        .on_change(move |value, _, cx| choice::preview(edit(skin, value), cx))
                        .on_commit(move |value, _, cx| choice::choose(commit(skin, value), cx)),
                ),
        )
}

fn sliders(skin: Skin, columns: u16) -> gpui::Div {
    let (low, high) = Skin::KEY_LIGHT;
    div()
        .mt(px(20.0))
        .grid()
        .grid_cols(columns)
        .gap(px(22.0))
        .child(slider(
            "ground",
            t!("mueSettings:theme.ground"),
            Range::new("settings.theme.hue", skin.hue, 0.0..=359.0).hues(),
            skin,
            |skin, hue| Skin { hue, ..skin },
        ))
        .child(slider(
            "key",
            t!("mueSettings:theme.key"),
            Range::new("settings.theme.keyHue", skin.key_hue, 0.0..=359.0).hues(),
            skin,
            with_key_hue,
        ))
        .child(slider(
            "strength",
            t!("mueSettings:theme.strength"),
            Range::new("settings.theme.chroma", skin.chroma, 0.0..=Skin::MAX_CHROMA),
            skin,
            |skin, chroma| Skin { chroma, ..skin },
        ))
        .child(slider(
            "light",
            t!("mueSettings:theme.light"),
            Range::new("settings.theme.keyLight", skin.key_light, low..=high),
            skin,
            |skin, key_light| Skin { key_light, ..skin },
        ))
}

/// Le code reçu, lu dans le presse-papiers : porté, ou refusé en le disant.
fn paste(cx: &mut App) {
    let text = cx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .unwrap_or_default();
    let said = if text.trim().is_empty() {
        t!("mueSettings:theme.nothingToPaste")
    } else if choice::apply_code(&text, cx) {
        t!("mueSettings:theme.applied")
    } else {
        t!("mueSettings:theme.refused", example = themes::code(Skin::BRAND))
    };
    toast::show(cx, said);
}

/// La phrase, le code, « Partager », « Coller ».
fn foot(skin: Skin) -> gpui::Div {
    let p = theme::palette();
    let code = themes::code(skin);
    let own = themes::ready_of(skin).is_none().then(|| {
        div()
            .text_size(px(14.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(p.text_secondary)
            .child(t!("mue:theme.custom"))
    });
    div()
        .mt(px(18.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .w_full()
                .mb(px(4.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(t!("mueSettings:theme.safe")),
        )
        .children(own)
        .child(
            div()
                .flex_none()
                .rounded(theme::RADIUS_SM)
                .bg(p.fill_medium)
                .px(px(11.0))
                .py(px(7.0))
                .font_family(theme::FONT_MONO)
                .text_size(px(13.0))
                .line_height(px(18.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_secondary)
                .child(code),
        )
        .child(
            Button::new("settings.theme.share", t!("mueSettings:theme.share"))
                .size(ButtonSize::Small)
                .icon(Icon::ShareNetwork)
                .on_click(|_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(choice::current_code()));
                    toast::show(cx, t!("mueSettings:theme.copied"));
                }),
        )
        .child(
            Button::new("settings.theme.paste", t!("mueSettings:theme.paste"))
                .size(ButtonSize::Small)
                .icon(Icon::Copy)
                .on_click(|_, _, cx| paste(cx)),
        )
}

/// Le panneau entier. `narrow` : la page n'a pas la place de huit miniatures.
pub fn theme_panel(narrow: bool, window: &Window) -> AnyElement {
    let p = theme::palette();
    let skin = live::theme();
    let chosen = themes::ready_of(skin).map(|found| found.id);
    let columns = if narrow { 4 } else { 8 };
    framed("colorTheme")
        .p(px(24.0))
        .child(title(t!("mueSettings:panels.colorTheme"), TitleSize::D2).max_width(super::body_width(window)))
        .child(
            div()
                .mt(px(6.0))
                .mb(px(18.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(t!("mueSettings:entries.colorTheme.description")),
        )
        .child(
            div().grid().grid_cols(columns).gap(px(10.0)).children(
                themes::READY
                    .iter()
                    .enumerate()
                    .map(|(rank, found)| ready(rank, found, chosen == Some(found.id))),
            ),
        )
        .child(sliders(skin, if narrow { 2 } else { 4 }))
        .child(foot(skin))
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grey_key_wakes_up_when_it_is_given_a_hue() {
        let silver = themes::READY[7].skin;
        assert_eq!(with_key_hue(silver, 20.0).key_chroma, AWAKE);
        let ink = with_key_hue(Skin::BRAND, 20.0);
        assert_eq!((ink.key_hue, ink.key_chroma), (20.0, Skin::BRAND.key_chroma));
    }
}
