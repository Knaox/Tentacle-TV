//! Le DESSIN d'un jeu de champs, avec les contrôles du kit : champ de saisie, champ à loupe, zone
//! de texte, interrupteur, sélecteur, curseur. Le libellé au-dessus, l'aide dessous.
use gpui::{AnyElement, Context, Div, Entity, IntoElement, Render, Window, div, prelude::*, px};
use tentacle_client::{ViewField, ViewFieldKind, ViewValue};
use tentacle_gpui_kit::components::{
    Field, InputEvent, InputState, SearchField, Select, Switch, TextArea, TextAreaState,
};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};

use super::values::{as_bool, is_empty, text_of, typed_number};
use super::{FieldEvent, FieldLayout, FieldSet};
use crate::look;

impl FieldSet {
    /// Une saisie : le texte reposé par l'app (la valeur du serveur) n'en est pas une.
    fn typed(&mut self, key: &str, text: String, number: bool, cx: &mut Context<Self>) {
        if self.synced.get(key) == Some(&text) && !self.edits.contains_key(key) {
            return;
        }
        let value = if number {
            typed_number(&text)
        } else {
            ViewValue::Text(text)
        };
        self.edit(key, value, cx);
    }

    /// Le texte à poser dans un champ de saisie : la saisie, sinon la valeur du serveur ; le
    /// booléen dit s'il faut le REPOSER (le serveur a changé une valeur qu'on n'a pas touchée).
    fn seed(&mut self, field: &ViewField, known: bool) -> (String, bool) {
        let server = text_of(&field.value);
        let reset = known && !self.edits.contains_key(&field.key) && self.synced.get(&field.key) != Some(&server);
        if reset || !known {
            self.synced.insert(field.key.clone(), server.clone());
        }
        let text = self.edits.get(&field.key).map_or(server, text_of);
        (text, reset)
    }

    fn input(&mut self, field: &ViewField, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(state) = self.inputs.get(&field.key).map(|(state, _)| state.clone()) {
            let (text, reset) = self.seed(field, true);
            if reset {
                state.update(cx, |state, cx| state.set_value(&text, window, cx));
            }
            return state;
        }
        let (text, _) = self.seed(field, false);
        let secret = field.kind == ViewFieldKind::Secret;
        let placeholder = match (&field.placeholder, secret && field.secret_set) {
            (_, true) => t!("extensionViews:secretSet"),
            (Some(placeholder), _) => placeholder.clone(),
            (None, _) => String::new(),
        };
        let state = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(placeholder)
                .default_value(text)
                .masked(secret)
        });
        let (key, number) = (field.key.clone(), field.kind == ViewFieldKind::Number);
        let subscription = cx.subscribe(
            &state,
            move |set: &mut FieldSet, state, event: &InputEvent, cx| match event {
                InputEvent::Change => {
                    let text = state.read(cx).value().to_string();
                    set.typed(&key, text, number, cx);
                }
                InputEvent::PressEnter { .. } => cx.emit(FieldEvent::Submit),
                _ => {}
            },
        );
        self.inputs.insert(field.key.clone(), (state.clone(), subscription));
        state
    }

    fn area(&mut self, field: &ViewField, window: &mut Window, cx: &mut Context<Self>) -> Entity<TextAreaState> {
        if let Some(state) = self.areas.get(&field.key).map(|(state, _)| state.clone()) {
            let (text, reset) = self.seed(field, true);
            if reset {
                state.update(cx, |state, cx| state.set_value(&text, window, cx));
            }
            return state;
        }
        let (text, _) = self.seed(field, false);
        let placeholder = field.placeholder.clone().unwrap_or_default();
        let state = cx.new(|cx| {
            TextAreaState::new(window, cx)
                .placeholder(placeholder)
                .default_value(text)
                .auto_grow(3, 10)
        });
        let key = field.key.clone();
        let subscription = cx.subscribe(&state, move |set: &mut FieldSet, state, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                let text = state.read(cx).value().to_string();
                set.typed(&key, text, false, cx);
            }
        });
        self.areas.insert(field.key.clone(), (state.clone(), subscription));
        state
    }

    /// Le contrôle d'un champ, seul.
    fn control(&mut self, field: &ViewField, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let id = look::id(&self.scope, &field.key);
        let value = self.value(&field.key);
        let missing = self.flagged && field.required && is_empty(&value);
        let me = cx.weak_entity();
        let key = field.key.clone();
        match field.kind {
            ViewFieldKind::Text | ViewFieldKind::Url | ViewFieldKind::Number | ViewFieldKind::Secret => {
                let state = self.input(field, window, cx);
                Field::new(&state).invalid(missing).into_any_element()
            }
            ViewFieldKind::Search => {
                let state = self.input(field, window, cx);
                let alone = self.fields.len() == 1;
                let field = SearchField::new(&state);
                match self.layout {
                    // Seul dans sa barre : le grand champ d'un hub ; à côté d'autres filtres : compact.
                    FieldLayout::Toolbar if alone => {
                        div().w_full().max_w(px(768.0)).child(field.large()).into_any_element()
                    }
                    FieldLayout::Toolbar => div().w(px(320.0)).child(field).into_any_element(),
                    FieldLayout::Row => div()
                        .flex_1()
                        .min_w(px(200.0))
                        .max_w(px(384.0))
                        .child(field)
                        .into_any_element(),
                    _ => field.into_any_element(),
                }
            }
            ViewFieldKind::Textarea => {
                let state = self.area(field, window, cx);
                TextArea::new(&state).invalid(missing).into_any_element()
            }
            ViewFieldKind::Toggle => Switch::new(id, as_bool(&value))
                .disabled(self.disabled)
                .on_change(move |on, _, cx| {
                    let _ = me.update(cx, |set, cx| set.edit(&key, ViewValue::Bool(on), cx));
                })
                .into_any_element(),
            // Des choix à aide : les boutons radio de CEF (« Place de la page » d'une administration).
            ViewFieldKind::Select if super::checklist::wants_checklist(field) => {
                self.radios(field, cx).into_any_element()
            }
            ViewFieldKind::Select => {
                let mut select = Select::new(id, text_of(&value)).disabled(self.disabled);
                if self.layout == FieldLayout::Toolbar {
                    select = select.pill();
                }
                for option in &field.options {
                    select = select.option(option.value.clone(), super::choice::option_label(option));
                }
                let options = field.options.clone();
                select
                    .on_select(move |chosen, _, cx| {
                        // Un choix désactivé (« déjà dans la bibliothèque ») ne se prend pas.
                        if options.iter().any(|option| option.value == chosen && option.disabled) {
                            return;
                        }
                        let _ = me.update(cx, |set, cx| set.edit(&key, ViewValue::Text(chosen.to_owned()), cx));
                    })
                    .into_any_element()
            }
            ViewFieldKind::Multiselect if super::checklist::wants_checklist(field) => {
                self.checklist(field, cx).into_any_element()
            }
            ViewFieldKind::Multiselect => self.chips(field, cx).into_any_element(),
            ViewFieldKind::Slider => self.slider(field, cx).into_any_element(),
            ViewFieldKind::Range => self.range(field, cx).into_any_element(),
        }
    }

    fn label(&self, field: &ViewField) -> Div {
        let p = theme::palette();
        let mut label = div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .text_size(px(13.0))
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.text_secondary)
            .child(field.label.clone());
        if field.required {
            label = label.child(div().text_color(p.status_error).child("*"));
        }
        label
    }

    fn hint(&self, field: &ViewField) -> Option<Div> {
        let p = theme::palette();
        let missing = self.flagged && field.required && is_empty(&self.value(&field.key));
        let text = if missing {
            Some(t!("extensionViews:required"))
        } else {
            field.hint.clone()
        }?;
        Some(
            div()
                .text_size(px(12.0))
                .line_height(px(17.0))
                .text_color(if missing { p.status_error } else { p.text_tertiary })
                .child(text),
        )
    }

    /// Un champ entier : son libellé, son contrôle, son aide.
    fn row(&mut self, field: &ViewField, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let control = self.control(field, window, cx);
        match (self.layout, field.kind) {
            // En ligne (cellule de tableau, bout d'une rangée), un champ de saisie n'a pas de place à
            // lui : la largeur de CEF (`max-w-[8rem]` pour un nombre).
            (FieldLayout::Inline, ViewFieldKind::Number) => {
                div().w(px(128.0)).flex_shrink_0().child(control).into_any_element()
            }
            (FieldLayout::Inline, ViewFieldKind::Text | ViewFieldKind::Url | ViewFieldKind::Secret) => {
                div().w(px(240.0)).flex_shrink_0().child(control).into_any_element()
            }
            (FieldLayout::Inline, _) => control,
            // En barre d'outils : la recherche et un sélecteur se disent eux-mêmes (texte d'attente,
            // choix courant), un interrupteur garde ses mots à sa gauche.
            (FieldLayout::Toolbar | FieldLayout::Row, ViewFieldKind::Search) => control,
            // CEF : le sélecteur d'une rangée d'outils est une PASTILLE à sa largeur (`Select::pill`).
            (FieldLayout::Toolbar | FieldLayout::Row, ViewFieldKind::Select) => {
                div().flex_none().child(control).into_any_element()
            }
            (FieldLayout::Toolbar | FieldLayout::Row, ViewFieldKind::Toggle) => div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(self.label(field))
                .child(control)
                .into_any_element(),
            (FieldLayout::Toolbar | FieldLayout::Row, _) => div()
                .min_w(px(260.0))
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(self.label(field))
                .child(control)
                .into_any_element(),
            // Dans une section du panneau : un champ seul ne redit pas le titre de sa section.
            (FieldLayout::Panel, kind) if self.fields.len() == 1 && kind != ViewFieldKind::Toggle => div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(control)
                .children(self.hint(field))
                .into_any_element(),
            // Un interrupteur : ses mots à gauche, lui à droite.
            (_, ViewFieldKind::Toggle) => div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(self.label(field))
                        .children(self.hint(field)),
                )
                .child(control)
                .into_any_element(),
            _ => div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(6.0))
                .child(self.label(field))
                .child(control)
                .children(self.hint(field))
                .into_any_element(),
        }
    }
}

impl Render for FieldSet {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fields = self.fields.clone();
        let mut column = match self.layout {
            FieldLayout::Inline => div().flex().items_center().gap(px(8.0)),
            FieldLayout::Toolbar => div().w_full().flex().flex_wrap().items_center().gap(px(10.0)),
            FieldLayout::Row => div().flex_1().min_w(px(200.0)).flex().items_center().gap(px(8.0)),
            FieldLayout::Stacked | FieldLayout::Panel => div().w_full().flex().flex_col().gap(px(16.0)),
        };
        for field in &fields {
            column = column.child(self.row(field, window, cx));
        }
        column
    }
}
