//! UNE NOTIFICATION (`NOTIF` de la maquette) : l'affiche du titre dont elle parle — sinon l'icône de son sujet —,
//! ce qu'elle dit, son état et l'heure ; non lue, un point de couleur vive. Toute la ligne mène à sa
//! destination ; la croix, au survol, la supprime (la ligne s'efface d'abord).
use gpui::{
    Animation, AnimationExt, AnyElement, Context, Div, ElementId, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px, size,
};
use tentacle_client::NotificationRow;
use tentacle_gpui_kit::components::{check, tip};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t, theme};

use super::Bell;
use super::visual::{ago_text, glyph_icon, library_item, title_text, tone_colors};

/// L'affiche d'une ligne (2:3).
const FACE_W: f32 = 46.0;
const FACE_H: f32 = 69.0;

pub fn render(bell: &Bell, row: &NotificationRow, cx: &mut Context<Bell>) -> AnyElement {
    let p = theme::palette();
    let selecting = bell.selecting;
    let selected = bell.selected.contains(&row.id);
    let group: SharedString = format!("notif-{}", row.id).into();
    let opened = row.clone();
    let line = div()
        .id(group.clone())
        .group(group.clone())
        .relative()
        .children(bench::probe(format!("notif.row.{}", row.id)))
        .flex()
        .items_start()
        .gap(px(14.0))
        .rounded(px(14.0))
        .px(px(8.0))
        .py(px(10.0))
        .cursor_pointer()
        .when(selecting && selected, |line| line.bg(p.accent_soft))
        .hover(|style| style.bg(theme::palette().fill_subtle))
        .on_click(cx.listener(move |bell, _, _, cx| bell.open_row(&opened, cx)))
        .child(face(bell, row))
        .child(text(row))
        .child(if selecting {
            div().flex_none().mt(px(4.0)).child(check(selected))
        } else {
            trailing(row, &group, cx)
        });
    if bell.deleting.contains(&row.id) {
        return line
            .with_animation(
                ElementId::Name(format!("notif-out-{}", row.id).into()),
                Animation::new(theme::DURATION_SHEET_OUT).with_easing(theme::ease_out()),
                |line, t| line.opacity(1.0 - t).ml(px(20.0 * t)).mr(px(-20.0 * t)),
            )
            .into_any_element();
    }
    line.into_any_element()
}

/// L'affiche, ou l'icône du sujet au ton de son état, à la même place.
fn face(bell: &Bell, row: &NotificationRow) -> Div {
    let p = theme::palette();
    let boxed = div()
        .relative()
        .w(px(FACE_W))
        .h(px(FACE_H))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.0))
        .overflow_hidden();
    let poster = library_item(row)
        .and_then(|id| bell.posters.get(id))
        .filter(|url| !url.is_empty());
    if let Some(url) = poster {
        return boxed.bg(p.surface_2).child(
            ImageBox::new(
                ElementId::Name(format!("notif-img-{}", row.id).into()),
                Some(url.clone()),
            )
            .display_size(size(px(FACE_W), px(FACE_H)))
            .rounded(px(7.0)),
        );
    }
    let (ink, fill) = tone_colors(row.visual.tone.unwrap_or("neutral"), &p);
    boxed.bg(fill).child(icon(glyph_icon(row.visual.glyph), px(22.0), ink))
}

fn text(row: &NotificationRow) -> Div {
    let p = theme::palette();
    let small = || {
        div()
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(p.text_tertiary)
    };
    let state = row.state.as_ref().map(|state| {
        let (ink, fill) = tone_colors(state.tone, &p);
        div()
            .flex_none()
            .rounded(px(6.0))
            .px(px(7.0))
            .py(px(1.0))
            .text_size(px(12.0))
            .line_height(px(17.0))
            .font_weight(theme::WEIGHT_650)
            .text_color(ink)
            .bg(fill)
            .child(i18n::tr(state.label_key))
    });
    div()
        .min_w_0()
        .flex_1()
        .child(
            div()
                .text_size(px(16.0))
                .line_height(px(22.0))
                .line_clamp(3)
                .font_weight(theme::WEIGHT_650)
                .text_color(if row.read { p.text_secondary } else { p.text_primary })
                .child(title_text(&row.display_title)),
        )
        .children(
            row.display_body
                .clone()
                .map(|body| small().mt(px(1.0)).line_clamp(2).child(body)),
        )
        .child(
            div()
                .mt(px(2.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .children(state)
                .child(small().child(ago_text(&row.ago))),
        )
}

/// Le point des non lues ; au survol, la croix prend sa place.
fn trailing(row: &NotificationRow, group: &SharedString, cx: &mut Context<Bell>) -> Div {
    let p = theme::palette();
    let id = row.id.clone();
    let cross_group: SharedString = format!("notif-x-{}", row.id).into();
    let cross = div()
        .id(ElementId::Name(format!("notif-delete-{}", row.id).into()))
        .group(cross_group.clone())
        .absolute()
        .top(px(-3.0))
        .right(px(-6.0))
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .opacity(0.0)
        .group_hover(group.clone(), |style| style.opacity(1.0))
        .hover(|style| style.bg(theme::palette().fill_medium))
        .tooltip(tip(t!("notifications:delete")))
        .on_click(cx.listener(move |bell, _, _, cx| {
            cx.stop_propagation();
            bell.delete_one(id.clone(), cx);
        }))
        .child(
            icon(Icon::X, px(14.0), p.text_tertiary)
                .group_hover(cross_group, |style| style.text_color(theme::palette().status_error_fg)),
        );
    let dot = (!row.read).then(|| {
        div()
            .absolute()
            .top(px(7.0))
            .right(px(4.0))
            .size(px(9.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.accent)
            .group_hover(group.clone(), |style| style.opacity(0.0))
    });
    div()
        .relative()
        .w(px(18.0))
        .h(px(24.0))
        .flex_none()
        .children(dot)
        .child(cross)
}
