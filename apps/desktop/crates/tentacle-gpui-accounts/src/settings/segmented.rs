//! Le CHOIX SEGMENTÉ (`SegmentedChoice.tsx`, `.ctl-segmented` / `.ctl-segment`) : une pilule
//! d'encre `--surface-2` (3 de marge, 2 d'écart), des segments de 34 de haut au moins (13 / 600,
//! 12 de marge), le retenu sur `--surface-4` en encre primaire ; au survol, un voile `--fill-soft`.
use gpui::{App, ClickEvent, ElementId, ParentElement, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::{bench, theme};

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub struct Segment {
    pub id: &'static str,
    pub label: SharedString,
}

pub fn segmented(
    group: &'static str,
    value: &str,
    segments: Vec<Segment>,
    on_change: impl Fn(&'static str) -> Click,
) -> gpui::Div {
    let p = theme::palette();
    // `inline-grid w-fit grid-cols-[repeat(n,minmax(0,auto))]` : chaque segment à SA largeur, la
    // pilule à celle de ses segments (jamais étirée par son parent : enveloppée dans un flex).
    let mut pill = div()
        .flex_none()
        .flex()
        .items_center()
        .gap(px(2.0))
        .p(px(3.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_2);
    for segment in segments {
        let on = segment.id == value;
        let id = ElementId::Name(format!("{group}-{}", segment.id).into());
        pill = pill.child(
            div()
                .id(id)
                .relative()
                .children(bench::probe(format!("settings.segment.{group}.{}", segment.id)))
                .min_h(px(34.0))
                .px(px(12.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .text_size(px(13.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(if on { p.text_primary } else { p.text_secondary })
                .when(on, |segment| segment.bg(p.surface_4))
                .when(!on, |segment| {
                    segment
                        .cursor_pointer()
                        .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
                })
                .child(segment.label)
                .on_click(on_change(segment.id)),
        );
    }
    div().flex().child(pill)
}
