//! Les LIGNES de « Personnaliser la colonne » (`NavBarEditorRow.tsx`) : dans la colonne, la POIGNÉE
//! seule démarre le glisser (un clic sur ↑, ↓ ou le retrait ne déplace rien par accident) ; hors
//! d'elle, un seul geste — l'ajouter (elle rejoint le bout).
use gpui::{
    AnimationExt, Context, Div, IntoElement, Render, SharedString, Stateful, WeakEntity, Window, div, prelude::*, px,
};
use tentacle_gpui_kit::bar::BarPage;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{i18n, t, theme};

use crate::bar_editor::Entry;
use crate::column::Column;
use crate::nav_rules::{moved, nudge};

/// La destination qu'on glisse (sa clé, son libellé, son icône), et ce qui suit le pointeur.
#[derive(Clone)]
struct Dragged(String, String, Icon);

/// La LIGNE qu'on glisse (`whileDrag={{ scale: 1.02 }}`) : poignée, icône et libellé, qui grandit
/// de 1 à 1,02 sous le pointeur (GPUI n'a pas d'échelle : la taille et le texte suivent).
struct Ghost(String, Icon);

/// La largeur d'une ligne dans le panneau (460, moins `px-4` de chaque côté).
const ROW_WIDTH: f32 = 428.0;

impl Render for Ghost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        div()
            .h(px(44.0))
            .w(px(ROW_WIDTH))
            .pl(px(4.0))
            .pr(px(6.0))
            .flex()
            .items_center()
            .gap(px(8.0))
            .rounded(theme::RADIUS_LG)
            .bg(p.surface_2)
            .shadow(theme::shadow_dropdown())
            .text_size(px(14.0))
            .text_color(p.text_primary)
            .child(div().size(px(32.0)).flex().items_center().justify_center().child(icon(
                Icon::DotsSixVertical,
                px(16.0),
                p.text_quaternary,
            )))
            .child(icon(self.1, px(16.0), p.text_secondary))
            .child(self.0.clone())
            .with_animation(
                "nav-editor-ghost",
                gpui::Animation::new(std::time::Duration::from_millis(160)).with_easing(theme::ease_out()),
                |row, t| {
                    let scale = 1.0 + 0.02 * t;
                    row.w(px(ROW_WIDTH * scale))
                        .h(px(44.0 * scale))
                        .text_size(px(14.0 * scale))
                },
            )
    }
}

type Act = std::rc::Rc<dyn Fn(&mut Column, &mut Context<Column>)>;

/// `icon-btn btn-sm` (32) ; `danger` : le survol rouge du retrait.
fn small_icon(
    id: SharedString,
    glyph: Icon,
    label: String,
    enabled: bool,
    danger: bool,
    nav: &WeakEntity<Column>,
    act: Act,
) -> Stateful<Div> {
    let p = theme::palette();
    let nav = nav.clone();
    div()
        .id(id)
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
        .tooltip(tentacle_gpui_kit::components::tip(label))
        .child(icon(glyph, px(16.0), p.text_secondary))
        .on_click(move |_, _, cx| {
            if enabled {
                nav.update(cx, |nav, cx| act(nav, cx)).ok();
            }
        })
}

fn kind_tag(kind: Option<&'static str>) -> Option<Div> {
    kind.map(|key| {
        div()
            .flex_none()
            .text_size(px(11.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .text_color(theme::palette().text_quaternary)
            .child(i18n::tr(key))
    })
}

pub(crate) fn pinned_row(entry: &Entry, pinned: &[String], nav: &WeakEntity<Column>) -> Stateful<Div> {
    let p = theme::palette();
    let at = pinned.iter().position(|key| *key == entry.key).unwrap_or(0);
    let key = entry.key.clone();
    let (up, down, out, drop_order) = (pinned.to_vec(), pinned.to_vec(), key.clone(), pinned.to_vec());
    let (key_up, key_down, key_drop) = (key.clone(), key.clone(), key.clone());
    let grip = div()
        .id(SharedString::from(format!("nav-editor-grip-{key}")))
        .h(px(36.0))
        .w(px(28.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(px(10.0))
        .cursor_grab()
        .tooltip(tentacle_gpui_kit::components::tip(t!(
            "nav:dragToReorder",
            name = entry.label
        )))
        .child(icon(Icon::DotsSixVertical, px(16.0), p.text_quaternary))
        .on_drag(
            Dragged(key.clone(), entry.label.clone(), entry.glyph),
            |dragged, _, _, cx| {
                let (label, glyph) = (dragged.1.clone(), dragged.2);
                cx.new(|_| Ghost(label, glyph))
            },
        );
    let label = entry.label.clone();
    let nav_drop = nav.clone();
    div()
        .id(SharedString::from(format!("nav-editor-pinned-{key}")))
        .relative()
        .h(px(44.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .pl(px(4.0))
        .pr(px(6.0))
        .rounded(theme::RADIUS_LG)
        .bg(p.surface_2)
        .drag_over::<Dragged>(move |style, _, _, _| style.bg(p.fill_soft))
        .on_drop(move |dragged: &Dragged, _, cx| {
            let order = moved(&drop_order, &dragged.0, &key_drop);
            nav_drop.update(cx, |nav, cx| nav.reorder(order, cx)).ok();
        })
        .child(grip)
        .child(icon(entry.glyph, px(16.0), p.text_secondary))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(14.0))
                .font_weight(theme::WEIGHT_MEDIUM)
                .text_color(p.text_primary)
                .child(label.clone()),
        )
        .children(kind_tag(entry.kind))
        .child(small_icon(
            format!("nav-editor-up-{key}").into(),
            Icon::CaretUp,
            t!("nav:moveUp", name = label),
            at > 0,
            false,
            nav,
            std::rc::Rc::new(move |nav, cx| nav.reorder(nudge(&up, &key_up, -1), cx)),
        ))
        .child(small_icon(
            format!("nav-editor-down-{key}").into(),
            Icon::CaretDown,
            t!("nav:moveDown", name = label),
            at + 1 < pinned.len(),
            false,
            nav,
            std::rc::Rc::new(move |nav, cx| nav.reorder(nudge(&down, &key_down, 1), cx)),
        ))
        .child(small_icon(
            format!("nav-editor-unpin-{key}").into(),
            Icon::PushPinSlash,
            i18n::tr("mue:column.remove"),
            true,
            true,
            nav,
            std::rc::Rc::new(move |nav, cx| nav.pin(out.clone(), false, cx)),
        ))
}

pub(crate) fn shelf_row(entry: &Entry, nav: &WeakEntity<Column>) -> Stateful<Div> {
    let p = theme::palette();
    let (nav, key) = (nav.clone(), entry.key.clone());
    div()
        .id(SharedString::from(format!("nav-editor-shelf-{key}")))
        .h(px(44.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .pl(px(12.0))
        .pr(px(6.0))
        .rounded(theme::RADIUS_LG)
        .hover(move |style| style.bg(p.fill_subtle))
        .child(icon(entry.glyph, px(16.0), p.text_tertiary))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .child(entry.label.clone()),
        )
        .children(kind_tag(entry.kind))
        .child(
            Button::new(SharedString::from(format!("nav-editor-pin-{key}")), i18n::tr("nav:pin"))
                .icon(Icon::PushPin)
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Small)
                .on_click(move |_, _, cx| {
                    nav.update(cx, |nav, cx| nav.pin(key.clone(), true, cx)).ok();
                }),
        )
}

/// Une page d'extension : son épingle est l'action nommée de la zone qui la fournit (aucune dépendance
/// vers elle). Son rang est celui de son extension : ni poignée, ni flèches.
pub(crate) fn page_row(page: &BarPage) -> Stateful<Div> {
    let p = theme::palette();
    let (key, pinned) = (page.key.to_string(), page.in_bar);
    let act = move |_: &gpui::ClickEvent, _: &mut Window, cx: &mut gpui::App| {
        let data = serde_json::json!({ "key": key, "pin": !pinned });
        if let Ok(action) = cx.build_action("extensions::PinPage", Some(data)) {
            // Envoyée APRÈS le clic : dans un `on_click`, la propagation repartirait.
            cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
        }
    };
    let button = if pinned {
        Button::new(
            SharedString::from(format!("nav-editor-page-unpin-{}", page.key)),
            i18n::tr("nav:unpin"),
        )
        .icon(Icon::PushPinSlash)
        .variant(ButtonVariant::Ghost)
    } else {
        Button::new(
            SharedString::from(format!("nav-editor-page-pin-{}", page.key)),
            i18n::tr("nav:pin"),
        )
        .icon(Icon::PushPin)
    };
    div()
        .id(SharedString::from(format!("nav-editor-page-{}", page.key)))
        .h(px(44.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .pl(px(12.0))
        .pr(px(6.0))
        .rounded(theme::RADIUS_LG)
        .when(pinned, |row| row.bg(p.surface_2))
        .child(icon(page.icon, px(16.0), p.text_secondary))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(px(14.0))
                .text_color(p.text_primary)
                .child(page.label.clone()),
        )
        .children(kind_tag(Some("nav:kindExtension")))
        .child(button.size(ButtonSize::Small).on_click(act))
}
