//! Les LIGNES de « Personnaliser la colonne » (`NavBarEditorRow.tsx`). Dans la colonne, la ligne se prend
//! toute entière, sauf ses boutons (↑, ↓, retirer) : un clic sur l'un d'eux ne déplace rien par accident.
//! Hors d'elle, un seul geste : l'y remettre.
use gpui::{
    AnyElement, Context, Div, MouseButton, MouseDownEvent, SharedString, Stateful, WeakEntity, div, prelude::*, px,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, tip};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::motion::mix_rgba;
use tentacle_gpui_kit::{bench, i18n, t, theme};

use crate::bar_editor::{Editor, Entry};
use crate::bar_editor_lift::{Line, ROW};
use crate::column::Column;
use crate::nav_rules::nudge;

/// De combien la ligne tenue déborde de chaque côté : elle est au-dessus des autres.
const RISE: f32 = 5.0;

type Act = Box<dyn Fn(&mut Column, &mut Context<Column>)>;

/// `icon-btn btn-sm` (32) ; `danger` : le survol rouge du retrait.
struct Small {
    id: String,
    glyph: Icon,
    label: String,
    enabled: bool,
    danger: bool,
}

impl Small {
    fn draw(self, nav: &WeakEntity<Column>, act: Act) -> Stateful<Div> {
        let p = theme::palette();
        let (nav, enabled, danger) = (nav.clone(), self.enabled, self.danger);
        div()
            .id(SharedString::from(self.id.clone()))
            .relative()
            .children(bench::probe(self.id))
            .size(px(32.0))
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .text_color(p.text_secondary)
            .when(!enabled, |button| button.opacity(0.45))
            .when(enabled, |button| {
                button.cursor_pointer().hover(move |style| {
                    if danger {
                        style.bg(p.danger_surface).text_color(p.status_error_fg)
                    } else {
                        style.bg(p.fill_subtle).text_color(p.text_primary)
                    }
                })
            })
            .tooltip(tip(self.label))
            .child(icon(self.glyph, px(16.0), p.text_secondary))
            .on_click(move |_, _, cx| {
                if enabled {
                    nav.update(cx, |nav, cx| act(nav, cx)).ok();
                }
            })
    }
}

/// ↑, ↓ et le retrait.
fn gestures(entry: &Entry, column: &[String], nav: &WeakEntity<Column>) -> [Stateful<Div>; 3] {
    let key = &entry.key;
    let at = column.iter().position(|known| known == key).unwrap_or(0);
    let step = |delta: isize| -> Act {
        let order = nudge(column, key, delta);
        Box::new(move |nav, cx| nav.reorder(order.clone(), cx))
    };
    let small = |name: &str, glyph, label, enabled, danger| Small {
        id: format!("nav-editor-{name}-{key}"),
        glyph,
        label,
        enabled,
        danger,
    };
    let out = key.clone();
    [
        small("up", Icon::CaretUp, t!("nav:moveUp", name = entry.label), at > 0, false).draw(nav, step(-1)),
        small(
            "down",
            Icon::CaretDown,
            t!("nav:moveDown", name = entry.label),
            at + 1 < column.len(),
            false,
        )
        .draw(nav, step(1)),
        small("unpin", Icon::PushPinSlash, i18n::tr("mue:column.remove"), true, true)
            .draw(nav, Box::new(move |nav, cx| nav.pin(out.clone(), false, cx))),
    ]
}

/// Remettre dans la colonne.
fn pin(entry: &Entry, nav: &WeakEntity<Column>) -> Button {
    let (nav, key) = (nav.clone(), entry.key.clone());
    Button::new(SharedString::from(format!("nav-editor-pin-{key}")), i18n::tr("nav:pin"))
        .icon(Icon::PushPin)
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .on_click(move |_, _, cx| {
            nav.update(cx, |nav, cx| nav.pin(key.clone(), true, cx)).ok();
        })
}

/// L'ombre des menus, à la mesure de ce que la ligne est soulevée.
fn shadow(lift: f32) -> Vec<gpui::BoxShadow> {
    let mut shadow = theme::shadow_dropdown();
    for layer in &mut shadow {
        layer.color.a *= lift;
    }
    shadow
}

/// Une ligne, à sa hauteur de l'image. `column` : l'ordre où elle est, si elle y est.
pub(crate) fn row(
    entry: &Entry,
    line: Line,
    column: &[String],
    held: bool,
    nav: &WeakEntity<Column>,
    cx: &mut Context<Editor>,
) -> AnyElement {
    let p = theme::palette();
    let inside = column.contains(&entry.key);
    let lift = line.lift.value.clamp(0.0, 1.0);
    let key = entry.key.clone();
    let press = cx.listener(move |editor, event: &MouseDownEvent, _, _| editor.press(key.clone(), event.position));
    let kind = entry.kind.map(|kind| {
        div()
            .flex_none()
            .text_size(px(12.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .text_color(p.text_tertiary)
            .child(i18n::tr(kind))
    });
    // Ce qui se prend : la poignée le dit, toute la ligne le fait.
    let body = div()
        .id(SharedString::from(format!("nav-editor-hold-{}", entry.key)))
        .relative()
        .children(bench::probe(format!("nav-editor-row-{}", entry.key)))
        .flex_1()
        .min_w_0()
        .h_full()
        .flex()
        .items_center()
        .gap(px(10.0))
        .when(inside, |body| {
            let body = body.child(icon(Icon::DotsSixVertical, px(16.0), p.text_tertiary));
            let body = body.on_mouse_down(MouseButton::Left, press);
            if held {
                body.cursor_grabbing()
            } else {
                body.cursor_grab()
            }
        })
        .child(icon(
            entry.glyph,
            px(17.0),
            if inside { p.text_secondary } else { p.text_tertiary },
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(14.0))
                .when(inside, |label| label.font_weight(theme::WEIGHT_MEDIUM))
                .text_color(if inside { p.text_primary } else { p.text_secondary })
                .child(entry.label.clone()),
        )
        .children(kind);
    div()
        .id(SharedString::from(format!("nav-editor-line-{}", entry.key)))
        .absolute()
        .top(px(line.y.value - lift))
        .left(px(-RISE * lift))
        .right(px(-RISE * lift))
        .h(px(ROW + 2.0 * lift))
        .pl(px(10.0 + RISE * lift))
        .pr(px(6.0 + RISE * lift))
        .flex()
        .items_center()
        .gap(px(4.0))
        .rounded(theme::RADIUS_LG)
        .map(|row| {
            if !inside {
                return row.hover(move |style| style.bg(p.fill_subtle));
            }
            // Tenue, elle passe au-dessus des autres ; sa teinte et son ombre montent et redescendent avec elle.
            let row = row.bg(mix_rgba(p.surface_2, p.surface_3, lift));
            row.when(lift > 0.0, |row| row.shadow(shadow(lift)))
        })
        .when(held, |row| row.occlude())
        .child(body)
        .map(|row| {
            if inside {
                row.children(gestures(entry, column, nav))
            } else {
                row.child(pin(entry, nav))
            }
        })
        .into_any_element()
}
