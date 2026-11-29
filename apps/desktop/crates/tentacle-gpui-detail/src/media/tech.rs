//! « INFOS TECHNIQUES » — `TechInfo.tsx` : sous le panneau « Informations », un bouton discret
//! (`btn btn-ghost btn-sm -ml-3`) dont le chevron tourne d'un quart (`rotate-90`, `duration-hover`,
//! `ease-out`) ; ouvert, un panneau (`ui-panel`, 768 au plus) : la vidéo, chaque piste audio, le
//! nombre de sous-titres. Le moteur a écrit les faits (`FicheTech`).
use std::f32::consts::FRAC_PI_2;

use gpui::{Context, Div, Transformation, div, prelude::*, px, radians};
use tentacle_client::FicheTech;
use tentacle_gpui_kit::cards::Tween;
use tentacle_gpui_kit::components::panel_opaque as panel;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, theme};

use super::MediaPage;

/// Le pli : ouvert ou non, et le tour du chevron.
pub struct TechState {
    open: bool,
    turn: Tween,
}

impl Default for TechState {
    fn default() -> Self {
        Self {
            open: false,
            turn: Tween::at(0.0),
        }
    }
}

impl TechState {
    pub fn turning(&self) -> bool {
        self.turn.is_running()
    }
}

impl MediaPage {
    fn toggle_tech(&mut self, cx: &mut Context<Self>) {
        self.tech.open = !self.tech.open;
        let target = if self.tech.open { 1.0 } else { 0.0 };
        self.tech.turn.go(target, theme::DURATION_HOVER, theme::ease_out());
        cx.notify();
    }
}

/// Une ligne du panneau (`flex flex-wrap items-center gap-x-3 gap-y-1`) ; le terme sur 112.
fn row(term: String, value: Div) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(12.0))
        .gap_y(px(4.0))
        .child(
            div()
                .w(px(112.0))
                .flex_none()
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_secondary)
                .child(term),
        )
        .child(value.flex().flex_wrap().items_center().gap(px(8.0)))
}

fn rows(tech: &FicheTech) -> Vec<Div> {
    let p = theme::palette();
    let mut rows = Vec::new();
    if let Some(video) = &tech.video {
        rows.push(row(
            i18n::tr("media:video"),
            div().child(video.clone()).children(tech.range.clone().map(|range| {
                // `.chip` : la puce du socle.
                div()
                    .px(px(8.0))
                    .py(px(2.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.fill_soft)
                    .text_color(p.text_secondary)
                    .child(range)
            })),
        ));
    }
    for (index, audio) in tech.audio.iter().enumerate() {
        rows.push(row(
            format!("{} {}", i18n::tr("media:audioTrack"), index + 1),
            div()
                .child(audio.label.clone())
                .children(
                    audio
                        .language
                        .clone()
                        .map(|language| div().text_color(p.text_quaternary).child(language.to_uppercase())),
                )
                .children(audio.channels.clone()),
        ));
    }
    if tech.subtitles > 0 {
        rows.push(row(
            i18n::tr("media:subtitleTracks"),
            div().child(tech.subtitles.to_string()),
        ));
    }
    rows
}

/// Le pli et son panneau ; rien sans faits techniques.
pub fn block(page: &MediaPage, tech: Option<&FicheTech>, cx: &mut Context<MediaPage>) -> Option<Div> {
    let tech = tech?;
    let p = theme::palette();
    // Le tour en cours redemande ses images depuis le rendu de la page (`MediaPage::render`).
    let turn = page.tech.turn.value(theme::ease_out());
    let button = div()
        .id("detail.tech")
        .relative()
        .children(bench::probe("detail.tech"))
        .ml(px(-12.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .h(px(32.0))
        .px(px(12.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(13.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_secondary)
        .cursor_pointer()
        .hover(|style| style.bg(p.fill_soft).text_color(p.text_primary))
        .child(
            icon(Icon::CaretRightBold, px(14.0), p.text_secondary)
                .with_transformation(Transformation::rotate(radians(FRAC_PI_2 * turn))),
        )
        .child(i18n::tr("media:techInfo"))
        .on_click(cx.listener(|page, _, _, cx| page.toggle_tech(cx)));
    Some(
        div()
            .mt(px(16.0))
            .flex()
            .flex_col()
            .items_start()
            .child(button)
            .when(page.tech.open, |block| {
                block.child(
                    panel()
                        .mt(px(8.0))
                        .w_full()
                        .max_w(px(768.0))
                        .p(px(16.0))
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(p.text_tertiary)
                        .children(rows(tech)),
                )
            }),
    )
}
