//! Les BOUTONS d'un geste : le bouton du kit à l'habit de son ton, son icône du contrat, et l'état
//! « en cours » dans l'image du clic (l'anneau à la place de l'icône, le bouton qui attend). Le menu
//! « ⋯ » d'une ligne range ses gestes dans le menu du kit.
use gpui::{AnyElement, Context, Div, IntoElement, div, prelude::*, px};
use tentacle_client::{ViewAction, ViewActionTone, ViewDo};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, IconButton, MenuItem, dropdown_right, menu, tip,
};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use crate::act::run_key;
use crate::look;
use crate::pane::Pane;
use crate::parts::spinner;

/// Le libellé d'un geste ; `{count}` y vaut le nombre d'éléments choisis (geste groupé).
pub fn label_of(action: &ViewAction, count: Option<usize>) -> String {
    match count {
        Some(count) => action.label.replace("{count}", &count.to_string()),
        None => action.label.clone(),
    }
}

/// Le bouton d'un geste EN VOL : la pilule du kit (mêmes mesures), l'anneau, l'encre qui attend.
pub(super) fn busy_pill(label: String, size: ButtonSize) -> Div {
    let p = theme::palette();
    let (height, padding, font) = match size {
        ButtonSize::Small => (32.0, 13.0, 13.0),
        ButtonSize::Medium => (40.0, 18.0, 14.0),
        ButtonSize::Large => (52.0, 26.0, 16.0),
    };
    div()
        .flex_none()
        .h(px(height))
        .px(px(padding))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_soft)
        .text_color(p.text_tertiary)
        .text_size(px(font))
        .font_weight(WEIGHT_SEMIBOLD)
        .whitespace_nowrap()
        .child(spinner(("ext-busy-ring", label.len()), 16.0, p.text_secondary))
        .child(label)
}

impl Pane {
    pub(crate) fn action_button(&mut self, action: &ViewAction, scope: &str, cx: &mut Context<Self>) -> AnyElement {
        self.action_button_sized(action, scope, ButtonSize::Medium, cx)
    }

    /// Le bouton d'un geste ; `scope` : ce qui le porte (la ligne, la case, la barre) — deux
    /// boutons du même geste sur deux lignes n'attendent pas l'un pour l'autre.
    pub(crate) fn action_button_sized(
        &mut self,
        action: &ViewAction,
        scope: &str,
        size: ButtonSize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.action_button_as(action, scope, size, look::button_variant(action.tone), cx)
    }

    /// Le bouton d'un geste dans un habit imposé (l'action d'un état vide : le bouton clair de la référence).
    pub(crate) fn action_button_as(
        &mut self,
        action: &ViewAction,
        scope: &str,
        size: ButtonSize,
        variant: ButtonVariant,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let label = label_of(action, None);
        if self.running.contains(&run_key(scope, &action.id)) {
            return busy_pill(label, size).into_any_element();
        }
        let id = look::id(scope, &format!("act-{}", action.id));
        let mut button = Button::new(id, label)
            .variant(variant)
            .size(size)
            .disabled(action.disabled);
        if let Some(glyph) = look::action_glyph(action) {
            button = button.icon(glyph);
        }
        // Un bouton qui ouvre une vue la prépare quand on le vise.
        let aimed = matches!(action.action, ViewDo::View { .. }).then(|| action.clone());
        let (action, scope_owned) = (action.clone(), scope.to_owned());
        let (probe, id) = (
            bench::probe(format!("ext.action.{}", action.id)),
            look::id(scope, &format!("aim-{}", action.id)),
        );
        // Un bouton posé sur un bloc cliquable (une ligne, une bannière) ne déclenche que LUI.
        let button = button.on_click(cx.listener(move |pane, _, _, cx| {
            cx.stop_propagation();
            pane.act(&action, &scope_owned, Default::default(), None, cx);
        }));
        let place = div().id(id).relative().flex_none();
        place
            .when_some(aimed, |place, aimed| {
                place.on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                    if *hovered {
                        pane.aim(Some(&aimed), cx);
                    }
                }))
            })
            .child(button)
            .children(probe)
            .into_any_element()
    }

    /// « Tout voir » : le LIEN d'accent d'un en-tête de rangée, son chevron.
    pub(crate) fn see_all_link(&mut self, action: &ViewAction, scope: &str, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let (owned, scope_owned) = (action.clone(), scope.to_owned());
        div()
            .id(look::id(scope, &format!("link-{}", action.id)))
            .relative()
            .flex_none()
            .h(px(32.0))
            .flex()
            .items_center()
            .gap(px(6.0))
            .text_size(px(14.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.accent)
            .whitespace_nowrap()
            .cursor_pointer()
            .hover(|style| style.opacity(0.8))
            .children(bench::probe(format!("ext.action.{}", action.id)))
            .child(label_of(action, None))
            .child(icon(Icon::CaretRight, px(14.0), p.accent))
            .on_click(cx.listener(move |pane, _, _, cx| {
                cx.stop_propagation();
                pane.act(&owned, &scope_owned, Default::default(), None, cx);
            }))
            .into_any_element()
    }

    /// Le menu « ⋯ » : les gestes d'une ligne (ou d'une rangée de tableau), ancré à droite.
    pub(crate) fn action_menu(&mut self, actions: &[ViewAction], scope: &str, cx: &mut Context<Self>) -> Option<Div> {
        if actions.is_empty() {
            return None;
        }
        let key = format!("{scope}/menu");
        let open = self.ui.menu.as_deref() == Some(key.as_str());
        let busy = actions
            .iter()
            .any(|action| self.running.contains(&run_key(scope, &action.id)));
        let toggle = key.clone();
        let trigger = IconButton::new(look::id(scope, "more"), Icon::DotsThree)
            .size(ButtonSize::Small)
            .on(open)
            .disabled(busy)
            .on_click(cx.listener(move |pane, _, _, cx| {
                cx.stop_propagation();
                pane.ui.menu = if pane.ui.menu.as_deref() == Some(toggle.as_str()) {
                    None
                } else {
                    Some(toggle.clone())
                };
                cx.notify();
            }));
        let trigger = div()
            .id(look::id(scope, "more-tip"))
            .tooltip(tip(t!("extensionViews:actions")))
            .child(trigger);
        let mut list = menu();
        for action in actions {
            let mut item = MenuItem::new(look::id(scope, &format!("menu-{}", action.id)), label_of(action, None))
                .disabled(action.disabled);
            if let Some(glyph) = look::action_glyph(action) {
                item = item.icon(glyph);
            }
            if action.tone == ViewActionTone::Danger {
                item = item.danger();
            }
            let (action, scope_owned) = (action.clone(), scope.to_owned());
            list = list.child(item.on_click(cx.listener(move |pane, _, _, cx| {
                cx.stop_propagation();
                pane.act(&action, &scope_owned, Default::default(), None, cx);
            })));
        }
        let closing = key;
        Some(dropdown_right(
            look::id(scope, "menu"),
            open,
            trigger,
            list,
            cx.listener(move |pane, _, _, cx| {
                if pane.ui.menu.as_deref() == Some(closing.as_str()) {
                    pane.ui.menu = None;
                    cx.notify();
                }
            }),
        ))
    }

    /// Une rangée de boutons (un bloc `actions`, le pied d'un avis, d'un en-tête).
    pub(crate) fn action_row(&mut self, actions: &[ViewAction], scope: &str, cx: &mut Context<Self>) -> Option<Div> {
        if actions.is_empty() {
            return None;
        }
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.0));
        for action in actions {
            row = row.child(self.action_button(action, scope, cx));
        }
        Some(row)
    }

    /// La rangée de gestes posée sur l'en-tête SOMBRE d'une fiche (l'en-tête de cinéma de la référence, sombre
    /// dans les deux thèmes) : l'action principale garde son dégradé, les autres prennent l'habit « sur image ».
    pub(crate) fn action_row_on_media(
        &mut self,
        actions: &[ViewAction],
        scope: &str,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if actions.is_empty() {
            return None;
        }
        let mut row = div().flex().flex_wrap().items_center().gap(px(8.0));
        for action in actions {
            // Ma liste, J'aime, Noter : des ronds à icône, à la suite des pilules (M-16).
            if super::hero_toggles::is_mark(action) {
                row = row.child(self.mark_on_media(action, scope, cx));
                continue;
            }
            let variant = match action.tone {
                ViewActionTone::Primary => look::button_variant(action.tone),
                _ => ButtonVariant::OnMedia,
            };
            row = row.child(self.action_button_as(action, scope, ButtonSize::Medium, variant, cx));
        }
        Some(row)
    }
}
