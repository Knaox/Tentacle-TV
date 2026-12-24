//! L'HABIT commun des sections (`.sec`, `.pan`, `.bar` de la maquette) : le titre étroit et sa phrase, le
//! panneau, les barres.
use gpui::{AnyElement, Div, IntoElement, ParentElement, Pixels, Styled, div, prelude::FluentBuilder, px, relative};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::motion::grow;
use tentacle_gpui_kit::theme;

/// L'écart au-dessus d'une section.
pub const SECTION_GAP: f32 = 56.0;

/// Le titre d'une section, sa phrase à côté.
pub fn heading(label: String, hint: Option<String>) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_wrap()
        .items_end()
        .gap_x(px(14.0))
        .gap_y(px(4.0))
        .child(title(label, TitleSize::D3))
        .children(hint.map(|hint| {
            div()
                .min_w_0()
                .pb(px(1.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(hint)
        }))
}

/// Une section : son titre, puis son contenu 18 points dessous.
pub fn section(label: String, hint: Option<String>, content: impl IntoElement) -> Div {
    div()
        .mt(px(SECTION_GAP))
        .child(heading(label, hint))
        .child(div().mt(px(18.0)).child(content))
}

/// Un panneau.
pub fn pan() -> Div {
    div()
        .min_w_0()
        .rounded(px(18.0))
        .bg(theme::palette().surface_1)
        .px(px(22.0))
        .py(px(20.0))
}

/// Un panneau titré.
pub fn titled_pan(label: String, content: impl IntoElement) -> Div {
    pan()
        .child(title(label, TitleSize::D3))
        .child(div().mt(px(14.0)).child(content))
}

/// Des boîtes de même largeur, `per_row` par rangée ; la dernière rangée garde les largeurs des autres.
pub fn rows(boxes: Vec<AnyElement>, per_row: u16) -> Div {
    div().grid().grid_cols(per_row.max(1)).gap(px(14.0)).children(boxes)
}

/// La largeur d'un titre dans un panneau de `rows`.
pub fn pan_room(room: Pixels, per_row: u16) -> Pixels {
    let count = f32::from(per_row.max(1));
    (room - px(14.0 * (count - 1.0))) / count - px(44.0)
}

/// Une petite phrase.
pub fn small(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .text_size(px(13.0))
        .line_height(px(19.0))
        .text_color(theme::palette().text_tertiary)
        .child(text.into())
}

/// Une ligne de barres : le nom, la barre, la valeur. `muted` : ce qui n'est pas nommé (« autres »).
pub struct Line {
    pub label: String,
    pub fill: f32,
    pub value: String,
    pub muted: bool,
}

/// Des barres d'une seule couleur, ancrées à gauche, leur bout arrondi.
pub fn bars(lines: Vec<Line>, label_width: f32) -> impl IntoElement + use<> {
    let p = theme::palette();
    // Deux panneaux peuvent avoir une ligne du même nom.
    let whole = lines
        .iter()
        .map(|line| line.label.as_str())
        .collect::<Vec<_>>()
        .join("|");
    let lengths = lines.iter().map(|line| line.fill.clamp(0.0, 1.0)).collect();
    let lines = lines.into_iter().enumerate();
    let list = lines.fold(div().flex().flex_col(), |list, (rank, line)| {
        let fill = line.fill.clamp(0.0, 1.0);
        let bar = div()
            .h(px(14.0))
            .w(relative(fill))
            .min_w(px(2.0))
            .rounded_r(px(5.0))
            .map(|bar| bar.bg(if line.muted { p.fill_strong } else { p.accent }));
        list.child(
            div()
                .min_h(px(34.0))
                .flex()
                .items_center()
                .gap(px(12.0))
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(theme::WEIGHT_MEDIUM)
                .child(
                    div()
                        .w(px(label_width))
                        .flex_none()
                        .line_clamp(2)
                        .text_color(if line.muted { p.text_tertiary } else { p.text_primary })
                        .child(line.label),
                )
                .child(div().min_w_0().flex_1().child(grow::bar(&whole, rank, bar)))
                .child(
                    div()
                        .flex_none()
                        .min_w(px(52.0))
                        .text_right()
                        .whitespace_nowrap()
                        .text_color(p.text_tertiary)
                        .child(line.value),
                ),
        )
    });
    grow::growing(whole, lengths, list)
}

/// La largeur de contenu au-dessous de laquelle deux colonnes se rangent l'une sous l'autre.
pub fn stacked(width: Pixels) -> bool {
    width < px(860.0)
}
