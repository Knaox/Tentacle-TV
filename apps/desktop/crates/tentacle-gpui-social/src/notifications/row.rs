//! Une NOTIFICATION (`NotifRow.tsx`) : son icône (celle de l'état s'il y en a un), ce qu'elle dit,
//! la pastille d'état et l'heure ; non lue, un point de marque et un titre appuyé. Toute la ligne
//! ouvre la destination ; la croix (au survol) la supprime, la ligne s'efface d'abord (`fadeOut`).
use gpui::{
    Animation, AnimationExt, AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};
use tentacle_client::NotificationRow;
use tentacle_gpui_kit::{Icon, i18n, icon, t, theme};

use super::Bell;
use super::visual::{ago_text, glyph_icon, title_text, tone_colors};

pub fn render(bell: &Bell, row: &NotificationRow, cx: &mut Context<Bell>) -> AnyElement {
    let p = theme::palette();
    let selecting = bell.selecting;
    let selected = bell.selected.contains(&row.id);
    let group: gpui::SharedString = format!("notif-{}", row.id).into();
    let opened = row.clone();
    let line = div()
        .id(group.clone())
        .group(group.clone())
        .relative()
        .flex()
        .items_start()
        .gap(px(12.0))
        .rounded(theme::RADIUS_LG)
        .px(px(12.0))
        .py(px(10.0))
        .cursor_pointer()
        .when(!row.read, |line| line.bg(p.fill_faint))
        .hover(|style| style.bg(theme::palette().fill_subtle))
        .on_click(cx.listener(move |bell, _, _, cx| bell.open_row(&opened, cx)))
        .when(!row.read && !selecting, |line| {
            // Le point des non lues : 6 de côté, à 4 du bord, centré en hauteur.
            line.child(
                div()
                    .absolute()
                    .left(px(4.0))
                    .top_0()
                    .bottom_0()
                    .flex()
                    .items_center()
                    .child(div().size(px(6.0)).rounded(theme::RADIUS_PILL).bg(p.accent)),
            )
        })
        .child(if selecting { check(selected) } else { glyph(row) })
        .child(text(row))
        .when(!selecting, |line| line.child(trailing(row, &group, cx)));
    if bell.deleting.contains(&row.id) {
        // `animate-fade-out` : 200 ms (`--duration-sheet-out`), `--ease-out`, 20 points vers la droite.
        return line
            .with_animation(
                gpui::ElementId::Name(format!("notif-out-{}", row.id).into()),
                Animation::new(theme::DURATION_SHEET_OUT).with_easing(theme::ease_out()),
                |line, t| line.opacity(1.0 - t).ml(px(20.0 * t)).mr(px(-20.0 * t)),
            )
            .into_any_element();
    }
    line.into_any_element()
}

/// L'icône de la ligne : 36 de côté, rayon 12, au ton de l'état (sinon l'encre tertiaire).
fn glyph(row: &NotificationRow) -> Div {
    let p = theme::palette();
    let (ink, fill) = tone_colors(row.visual.tone.unwrap_or("neutral"), &p);
    div()
        .mt(px(2.0))
        .size(px(36.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_LG)
        .bg(fill)
        .child(icon(glyph_icon(row.visual.glyph), px(18.0), ink))
}

/// La case de la sélection : 20 de côté, rayon 6 ; cochée, l'accent et la coche grasse.
fn check(selected: bool) -> Div {
    let p = theme::palette();
    let case = div()
        .mt(px(8.0))
        .size(px(20.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_SM)
        .border_1();
    if selected {
        case.border_color(gpui::transparent_black())
            .bg(p.accent)
            .child(icon(Icon::CheckBold, px(14.0), p.on_accent))
    } else {
        case.border_color(p.border_strong)
    }
}

fn text(row: &NotificationRow) -> Div {
    let p = theme::palette();
    let title = div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .line_clamp(2)
        .when(!row.read, |title| {
            title.font_weight(FontWeight::SEMIBOLD).text_color(p.text_primary)
        })
        .when(row.read, |title| title.text_color(p.text_secondary))
        .child(title_text(&row.display_title));
    let meta = div()
        .mt(px(6.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .when_some(row.state.as_ref(), |meta, state| {
            let (ink, fill) = tone_colors(state.tone, &p);
            meta.child(
                div()
                    .flex_none()
                    .rounded(theme::RADIUS_PILL)
                    .px(px(8.0))
                    .py(px(2.0))
                    .text_size(px(11.0))
                    .line_height(px(16.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(ink)
                    .bg(fill)
                    .child(i18n::tr(state.label_key)),
            )
        })
        .child(
            div()
                .text_size(px(11.0))
                .line_height(px(16.0))
                .text_color(p.text_quaternary)
                .child(ago_text(&row.ago)),
        );
    div()
        .min_w_0()
        .flex_1()
        .child(title)
        .when_some(row.display_body.clone(), |text, body| {
            text.child(
                div()
                    .mt(px(2.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .line_clamp(2)
                    .text_color(p.text_tertiary)
                    .child(body),
            )
        })
        .child(meta)
}

/// La croix (visible au survol de la ligne) et le chevron d'une ligne qui mène quelque part.
fn trailing(row: &NotificationRow, group: &gpui::SharedString, cx: &mut Context<Bell>) -> Div {
    let p = theme::palette();
    let id = row.id.clone();
    let cross = div()
        .id(gpui::ElementId::Name(format!("notif-delete-{}", row.id).into()))
        .group(format!("notif-x-{}", row.id))
        .size(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .opacity(0.0)
        .group_hover(group.clone(), |style| style.opacity(1.0))
        .hover(|style| style.bg(theme::palette().fill_soft))
        .tooltip(tentacle_gpui_kit::components::tip(t!("notifications:delete")))
        .on_click(cx.listener(move |bell, _, _, cx| {
            cx.stop_propagation();
            bell.delete_one(id.clone(), cx);
        }))
        .child(
            icon(Icon::X, px(14.0), p.text_quaternary).group_hover(format!("notif-x-{}", row.id), |style| {
                style.text_color(theme::palette().status_error_fg)
            }),
        );
    div()
        .flex()
        .flex_none()
        .items_center()
        .self_center()
        .child(cross)
        .when(super::destination::leads_somewhere(row), |trailing| {
            trailing.child(icon(Icon::CaretRight, px(16.0), p.text_quaternary))
        })
}
