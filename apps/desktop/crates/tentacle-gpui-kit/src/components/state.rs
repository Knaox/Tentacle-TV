//! Les états d'un écran que TOUT écran rend : en attente, vide, refusé.
use gpui::{AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};
use tentacle_client::{ProblemAvailability, page_problem_of_refusal};

use super::page_problem::{translate, values_of};
use super::trouble::{Kept, Room, SEA, Trouble, is_silence, measured, retry_button, retry_note, scene};
use crate::engine::Refused;
use crate::theme::{self, TextScaleExt};

fn centered() -> gpui::Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .p(px(32.0))
}

/// L'attente d'une page entière (une liste préfère ses squelettes à sa forme).
pub fn loading_state() -> impl IntoElement {
    centered().child(
        div()
            .text_color(theme::palette().text_tertiary)
            .child(crate::i18n::tr("common:loading")),
    )
}

/// Rien à montrer : un titre à l'affiche, une phrase (déjà traduits).
pub fn empty_state(title: impl Into<SharedString>, hint: impl Into<SharedString>) -> impl IntoElement {
    let p = theme::palette();
    centered()
        .child(
            div()
                .text_scale(theme::DISPLAY_3)
                .text_center()
                .text_color(p.text_primary)
                .child(theme::title_text(title)),
        )
        .child(
            div()
                .max_w(px(520.0))
                .text_center()
                .text_color(p.text_secondary)
                .child(hint.into()),
        )
}

/// Rien à montrer dans une PARTIE de page (une grille filtrée, une liste) : le titre à l'affiche, une
/// phrase, et la sortie qui va avec. Sans pastille ni pictogramme : les mots suffisent.
pub fn empty_part(
    title: impl Into<SharedString>,
    hint: Option<SharedString>,
    actions: impl IntoIterator<Item = AnyElement>,
) -> gpui::Div {
    let p = theme::palette();
    let mut actions = actions.into_iter().peekable();
    let foot = actions.peek().is_some().then(|| {
        div()
            .mt(px(10.0))
            .flex()
            .flex_wrap()
            .justify_center()
            .gap(px(8.0))
            .children(actions)
    });
    div()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .px(px(32.0))
        .py(px(72.0))
        .child(
            div()
                .max_w(px(640.0))
                .text_scale(theme::DISPLAY_3)
                .text_center()
                .text_color(p.text_primary)
                .child(theme::title_text(title)),
        )
        .children(hint.map(|hint| {
            div()
                .max_w(px(520.0))
                .text_size(px(15.0))
                .line_height(px(22.5))
                .text_center()
                .text_color(p.text_secondary)
                .child(hint)
        }))
        .children(foot)
}

/// Un refus du moteur : la phrase vient de la clé i18n de l'écran. À l'échelle d'une PAGE, c'est un grand
/// incident (`trouble`) : le serveur muet s'y dit « Le large ne répond plus. », toute autre cause garde
/// ses mots. Dans une rangée ou un panneau : la phrase, « Réessayer », le code discret dessous.
pub fn error_state(message: impl Into<SharedString>, refused: &Refused) -> ErrorState {
    ErrorState {
        message: message.into(),
        code: refused.code.clone().into(),
    }
}

#[derive(IntoElement)]
pub struct ErrorState {
    message: SharedString,
    code: SharedString,
}

impl RenderOnce for ErrorState {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        measured("error-state-room", window, cx, move |room, window, cx| {
            if room.is_page() {
                self.page(room, window, cx)
            } else {
                self.part(cx)
            }
        })
    }
}

impl ErrorState {
    fn page(self, room: Room, window: &mut Window, cx: &mut App) -> AnyElement {
        let model = page_problem_of_refusal(&self.code, ProblemAvailability::default(), crate::session::direct(cx));
        let silent = is_silence(&model.reason_key);
        let kept = window.use_keyed_state("error-state-kept", cx, |_, cx| Kept::read(cx));
        let mut lines = Vec::new();
        let mut actions = Vec::new();
        if silent {
            theme::film::show_skin(SEA, cx);
            lines.push(crate::i18n::tr("mue:trouble.unreachable"));
            if crate::connectivity::auto_episode(cx).is_some() {
                lines.push(crate::i18n::tr("mue:trouble.retrying"));
            }
            if let Some((says, button)) = kept.read(cx).offer() {
                lines.push(says);
                actions.push(button);
            }
        } else {
            let values = values_of(&model);
            lines.push(translate(&model.reason_key, &values));
            lines.extend(model.hint_key.as_ref().map(|key| translate(key, &values)));
        }
        actions.push(retry_button("trouble.retry", cx));
        actions.extend(retry_note(crate::connectivity::retry_phase(cx)).map(IntoElement::into_any_element));
        let trouble = Trouble {
            title: if silent {
                crate::i18n::tr("mue:trouble.seaSilent").into()
            } else {
                self.message
            },
            lines,
            actions,
            below: Some(code_line(self.code).into_any_element()),
            dimmed: silent,
        };
        scene(trouble, room, window, cx).into_any_element()
    }

    fn part(self, cx: &App) -> AnyElement {
        let p = theme::palette();
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.0))
            .p(px(20.0))
            .text_center()
            .child(
                div()
                    .text_size(px(16.0))
                    .line_height(px(23.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(self.message),
            )
            .child(retry_button("trouble.retry-part", cx))
            .child(code_line(self.code))
            .into_any_element()
    }
}

/// Le code du refus, discret : ce que l'on recopie à qui aide.
fn code_line(code: SharedString) -> gpui::Div {
    div()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(theme::palette().text_tertiary)
        .child(code)
}
