//! La MINI-CARTE d'aperçu — `PreviewFrame`, `PreviewMedia`, `PreviewPanel` du web : une carte de
//! graphite posée sur sa carte, plus grande ; en haut la vidéo 16:9 (sur l'image fixe du titre,
//! sous un voile et le bouton du son), dessous le bandeau. Elle reste sombre dans les deux
//! schémas (seule son ombre change) : ce qui est posé sur un média ne suit pas le thème.
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Div, SharedString, Stateful, Window, div, linear_color_stop,
    linear_gradient, point, prelude::*, px, relative,
};

use super::metrics::MiniMetrics;
use super::motion::MiniPhase;
use crate::cards::tip;
use crate::images::{ImageBox, Placeholder};
use crate::theme::{self, WEIGHT_650};
use crate::{Icon, i18n, icon};

/// `--pv-panel-face` : la face du bandeau sous la vidéo (`#141416` éclairé de 4 % de blanc).
const PANEL_FACE: u32 = 0x1D1D1F;
/// `--pv-panel-bottom`.
const PANEL_BOTTOM: u32 = 0x0E0E10;
/// `--pv-panel-top` : le fond sous la vidéo tant qu'elle n'a pas d'image.
const PANEL_TOP: u32 = 0x141416;

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Ce que la mini-carte porte.
pub struct MiniParts {
    /// L'image fixe du titre (son fond), sous la vidéo, et sa taille de décodage : la scène à sa
    /// taille FINALE (celle que `still.rs` a fait décoder d'avance).
    pub backdrop_url: Option<String>,
    pub backdrop_size: Option<gpui::Size<gpui::Pixels>>,
    /// L'élément vidéo (il remplit la scène) et l'avancée de son fondu.
    pub video: Option<AnyElement>,
    pub video_fade: f32,
    pub muted: bool,
    pub on_mute: Click,
    /// La réglette du volume, à gauche du rond du son.
    pub volume: super::volume::VolumeParts,
    pub tray: Div,
    pub stars: Option<AnyElement>,
    pub logo_url: Option<String>,
    pub name: String,
    pub lines: Vec<Div>,
}

fn shadow(color: gpui::Rgba, y: f32, blur: f32, spread: f32, inset: bool) -> BoxShadow {
    BoxShadow {
        color: color.into(),
        offset: point(px(0.0), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset,
    }
}

/// L'ombre de la surface : celle du sombre, ou celle que le thème clair lui donne.
fn surface_shadow() -> Vec<BoxShadow> {
    match theme::mode() {
        theme::ThemeMode::Dark => vec![
            shadow(theme::hex_alpha(0x000000, 0.9), 32.0, 64.0, -24.0, false),
            shadow(theme::hex_alpha(0xFFFFFF, 0.06), 0.0, 0.0, 1.0, false),
        ],
        theme::ThemeMode::Light => vec![
            shadow(theme::hex_alpha(0x0B0B10, 0.45), 26.0, 52.0, -18.0, false),
            shadow(theme::hex_alpha(0x0B0B10, 0.28), 8.0, 18.0, -8.0, false),
            shadow(theme::hex_alpha(0x0B0B10, 0.08), 0.0, 0.0, 1.0, false),
        ],
    }
}

/// Le bouton du son (`.card-preview-mute`), au coin de la vidéo.
fn sound_button(id: SharedString, m: &MiniMetrics, muted: bool, on_click: Click) -> Stateful<Div> {
    let (glyph, key) = if muted {
        (Icon::SpeakerX, "trailerPreview:unmute")
    } else {
        (Icon::SpeakerHigh, "trailerPreview:mute")
    };
    let side = m.mute;
    let pressed = side * theme::PRESS_SCALE;
    let mark = crate::bench::probe(id.clone());
    div()
        .id(id)
        .children(mark)
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(side))
        .rounded(theme::RADIUS_PILL)
        // `rgb(28 28 30 / 0.6)`, au survol `rgb(44 44 48 / 0.78)` : écrits en dur par le web.
        .bg(theme::hex_alpha(0x1C1C1E, 0.6))
        .hover(|style| style.bg(theme::hex_alpha(0x2C2C30, 0.78)))
        .active(move |style| style.size(px(pressed)))
        .cursor_pointer()
        .tooltip(tip::text(i18n::tr(key)))
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .child(icon(glyph, px(side * 0.46), theme::hex(0xFFFFFF)))
}

/// Le voile du bas de la vidéo : `linear-gradient(0deg, #1d1d1f 0%, rgb(29 29 31 / .5) 7%,
/// transparent 17%)` — deux bandes, la vidéo se fond dans le bandeau.
fn veil() -> [Div; 2] {
    let face = |alpha: f32, at: f32| linear_color_stop(theme::hex_alpha(PANEL_FACE, alpha), at);
    [
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(relative(0.83))
            .h(relative(0.10))
            .bg(linear_gradient(180.0, face(0.0, 0.0), face(0.5, 1.0))),
        div()
            .absolute()
            .left_0()
            .right_0()
            .top(relative(0.93))
            .bottom_0()
            .bg(linear_gradient(180.0, face(0.5, 0.0), face(1.0, 1.0))),
    ]
}

/// La mini-carte à cette taille : `width` × `height` à cet instant de sa transition, `stage` la
/// hauteur de sa vidéo. Les cotes de son contenu suivent sa largeur du moment.
pub fn mini_card(key: &str, width: f32, height: f32, stage: f32, phase: MiniPhase, parts: MiniParts) -> Div {
    let m = MiniMetrics::of(width);
    let radius = theme::RADIUS_LG;
    let panel_height = (height - stage).max(0.0);
    let (air_above, air_between) = m.air(panel_height, parts.lines.len());

    let backdrop = ImageBox::new(SharedString::from(format!("mini-backdrop-{key}")), parts.backdrop_url)
        .placeholder(Placeholder::None)
        // L'image porte les coins du haut de la mini-carte (ceux du bas se fondent sous le voile).
        .rounded(radius)
        .eager();
    let backdrop = match parts.backdrop_size {
        Some(size) => backdrop.display_size(size),
        None => backdrop,
    };
    let mut scene = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(stage))
        .rounded_t(radius)
        .bg(theme::hex(PANEL_TOP))
        .child(backdrop);
    if let Some(video) = parts.video {
        scene = scene.child(div().absolute().inset_0().opacity(parts.video_fade).child(video));
    }
    let scene = scene
        .children(veil())
        .child(
            div()
                .absolute()
                .inset_0()
                .opacity(phase.content)
                .child(super::volume::sound_group(
                    SharedString::from(format!("card.{key}.mini.sound-group")),
                    &m,
                    sound_button(
                        SharedString::from(format!("card.{key}.mini.sound")),
                        &m,
                        parts.muted,
                        parts.on_mute,
                    ),
                    parts.volume,
                )),
        );

    let title = match parts.logo_url {
        Some(url) => div().h(px(m.logo)).w(px(width * 0.5)).child(
            ImageBox::new(SharedString::from(format!("mini-logo-{key}")), Some(url))
                .placeholder(Placeholder::None)
                .object_fit(gpui::ObjectFit::Contain)
                .object_left()
                .eager(),
        ),
        // `.card-preview-name`.
        None => div()
            .min_w_0()
            .truncate()
            .text_size(px(m.title))
            .line_height(px(m.title * 1.25))
            .font_weight(WEIGHT_650)
            .text_color(theme::hex_alpha(0xFFFFFF, 0.92))
            .child(parts.name),
    };
    let mut panel = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .top(px(stage))
        .rounded_b(radius)
        .bg(linear_gradient(
            180.0,
            linear_color_stop(theme::hex(PANEL_FACE), 0.0),
            linear_color_stop(theme::hex(PANEL_BOTTOM), 1.0),
        ))
        .overflow_hidden()
        .child(
            div()
                .flex()
                .flex_col()
                .pt(px(m.pad_top))
                .px(px(m.pad_x))
                .opacity(phase.content)
                // Le bandeau monte de 6 points en paraissant (`translateY(6px)`).
                .mt(px(6.0 * (1.0 - phase.content)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .min_h(px(m.primary))
                        .mt(px(air_above))
                        .mb(px(m.tray_gap + air_between))
                        .child(parts.tray),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .mt(px(m.row_gap))
                        .min_h(px(m.logo))
                        .child(title)
                        .children(
                            parts
                                .stars
                                .map(|stars| div().flex_none().ml(px(m.rating_gap)).child(stars)),
                        ),
                )
                .children(parts.lines.into_iter().enumerate().map(|(index, line)| {
                    let top = if index == 0 { m.row_gap + m.line_top } else { m.row_gap };
                    div().mt(px(top)).child(line)
                })),
        );
    // Le reflet du bord (`::after`) : `inset 0 1px 0 rgb(255 255 255 / .08)` et le filet à 4 %.
    panel = panel.child(div());
    let edge = div().absolute().inset_0().rounded(radius).shadow(vec![
        shadow(theme::hex_alpha(0xFFFFFF, 0.08), 1.0, 0.0, 0.0, true),
        shadow(theme::hex_alpha(0xFFFFFF, 0.04), 0.0, 0.0, 1.0, true),
    ]);
    div()
        .w(px(width))
        .h(px(height))
        .rounded(radius)
        .shadow(surface_shadow())
        .opacity(phase.fade)
        .child(scene)
        .child(panel)
        .child(edge)
}
