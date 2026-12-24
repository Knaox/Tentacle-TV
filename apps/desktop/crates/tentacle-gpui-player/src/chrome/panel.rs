//! Les PANNEAUX du lecteur (`.side`, `.opt`) — la vitesse, le menu des pistes et de la qualité (`choice.rs`) : UNE
//! matière. À droite, au-dessus du pied, coins de 22 ; des lignes de 38 dont la coche est à droite, blanche. Ni
//! en-tête ni croix : le bouton qui l'a ouvert, Échap ou l'image le ferment.
//!
//! Verre allumé (`glass::enabled()`), le panneau est un vrai verre SOMBRE quel que soit le thème,
//! teinté de graphite — sans teinte à lui il prendrait celle de la page, donc du violet. Sinon, une
//! encre dense : GPUI ne sait pas flouter la vidéo, et on doit pouvoir y lire sur un film blanc.

use std::sync::Arc;

use gpui::{
    App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::paint::frost;
use tentacle_gpui_kit::theme::{self, ShadowLayer, WEIGHT_650, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, motion};

use super::tokens::{
    HEAD_INLINE, HOVER, PANEL_PAD, PANEL_RADIUS, WEIGHT_550, fg, fg_2, fg_3, ink_deep, panel_bottom, tabular_nums, veil,
};

/// Ce que la maquette laisse au-dessus et au-dessous d'un panneau (`max-height: calc(100% - 240px)`).
const AROUND: Pixels = px(240.0);
const LEAST: Pixels = px(160.0);

/// La surface : elle flotte sur la vidéo. L'encart « Vous regardez encore ? » la prend aussi.
pub fn surface(id: &'static str) -> GlassSurface {
    // Dans le verre, le graphite un peu plus qu'à demi : le film s'y devine, l'encre blanche s'y lit — même
    // sur un film blanc, fenêtre au second plan (AppKit y éclaircit son verre).
    let tint = Rgba { a: 0.58, ..ink_deep() };
    glass::surface(
        id,
        GlassSpec::surface().radius(f32::from(PANEL_RADIUS)).dark().tint(tint),
    )
    .rounded(PANEL_RADIUS)
    .bg(ink_deep())
    .shadow(theme::box_shadow(&[ShadowLayer {
        x: 0.0,
        y: 30.0,
        blur: 60.0,
        spread: -20.0,
        color: hex_alpha(0x000000, 0.9),
        inset: false,
    }]))
    .habit_child(frost::rim(PANEL_RADIUS))
    .text_color(fg())
}

/// Il monte d'autant en paraissant.
const RISE: f32 = 14.0;

/// Un panneau de `width`, à sa place dans une scène haute de `area`, à `level` de son entrée (1 : posé).
pub fn panel(id: &'static str, width: Pixels, area: Pixels, level: f32) -> GlassSurface {
    surface(id)
        .absolute()
        .right(HEAD_INLINE)
        .bottom(panel_bottom() - px(RISE * (1.0 - level)))
        .opacity(level)
        .w(width)
        .max_h((area - AROUND).max(LEAST))
        .flex()
        .flex_col()
        .overflow_hidden()
        .occlude()
}

/// Le corps d'un panneau : il défile s'il dépasse. La marge est DANS ce qui défile, comme la maquette.
pub fn scroll(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .min_h_0()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .p(PANEL_PAD)
        .overflow_y_scroll()
}

/// Un intertitre (`.h4` : 16 / 650).
pub fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .text_size(px(16.0))
        .line_height(px(21.6))
        .font_weight(WEIGHT_650)
        .text_color(fg())
        .child(text.into())
}

/// Une section : son intertitre, ses lignes.
pub fn section(title: impl Into<SharedString>, rows: impl IntoIterator<Item = impl IntoElement>) -> Div {
    div()
        .flex_none()
        .flex()
        .flex_col()
        .child(heading(title).mb(px(4.0)))
        .children(rows)
}

/// Une ligne à choisir (`.opt`). `body` : son libellé et ses marques ; `meta` : ce qui la précise.
pub fn option(
    window: &mut Window,
    cx: &mut App,
    id: impl Into<ElementId>,
    active: bool,
    body: impl IntoElement,
    meta: Option<SharedString>,
) -> Stateful<Div> {
    let id: ElementId = id.into();
    let mark = bench::probe(format!("option.{id}"));
    let key = ElementId::NamedChild(Arc::new(id.clone()), "option-hover".into());
    let (level, track) = motion::hover(key, (HOVER, HOVER), theme::ease_css(), window, cx);
    div()
        .id(id)
        .relative()
        .children(mark)
        .flex_none()
        .w_full()
        .min_h(px(38.0))
        .px(px(10.0))
        .py(px(7.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(px(10.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .font_weight(WEIGHT_550)
        .text_color(if active { fg() } else { fg_2() })
        .bg(motion::mix_rgba(Rgba { a: 0.0, ..veil() }, veil(), level))
        .cursor_pointer()
        .on_hover(track)
        .child(
            div()
                .min_w_0()
                .flex_1()
                .flex()
                .items_center()
                .gap(px(7.0))
                .overflow_hidden()
                .child(body),
        )
        .children(meta.map(|meta| {
            div()
                .flex_none()
                .text_size(px(13.0))
                .line_height(px(18.0))
                .text_color(fg_3())
                .font_features(tabular_nums())
                .child(meta)
        }))
        // La coche garde sa place : les précisions d'une liste restent alignées.
        .child(
            div()
                .flex_none()
                .w(px(18.0))
                .children(active.then(|| icon(Icon::CheckBold, px(18.0), fg()))),
        )
}

/// Une marque dans une ligne : « Auto », « HDR », « 8 Mbps » (`.tag`).
pub fn mark(label: impl Into<SharedString>) -> Div {
    div()
        .flex_none()
        .px(px(7.0))
        .py(px(2.0))
        .rounded(px(6.0))
        .bg(hex_alpha(0xFFFFFF, 0.15))
        .text_color(fg_2())
        .text_size(px(12.0))
        .line_height(px(16.0))
        .font_weight(WEIGHT_650)
        .child(label.into())
}
