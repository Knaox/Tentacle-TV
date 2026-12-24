//! L'ÉCRAN d'une mise à jour OBLIGATOIRE : l'app ne s'utilise plus tant qu'elle n'est pas à jour. Une scène plein
//! cadre, cousine de « Perdu en mer » : ce qu'il faut faire en très grand, la mascotte à côté. Elle prend tout le
//! pointeur et la molette, le focus dedans : toute touche est avalée, Entrée et Espace valent le bouton (les règles
//! de `updateLockRules.ts`). Elle dit POURQUOI (la raison du manifeste signé) et offre le bouton du canal.
use gpui::{AnyElement, App, FocusHandle, KeyDownEvent, Window, div, prelude::*, px};
use tentacle_client::{AppUpdateAction, AppUpdatePhase, AppUpdateView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, GreatScene, great_scene};
use tentacle_gpui_kit::notice::{quiet_link, strip};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme;

use super::pieces::working;
use super::words::{button_words, channel_hint, localized, phase_words};
use super::{act, press};

/// Ce qui avance : le ruban pendant le téléchargement, sinon l'étape en mots.
fn advance(view: &AppUpdateView) -> Option<AnyElement> {
    let words = phase_words(view).filter(|_| view.phase != AppUpdatePhase::Ready);
    let done = view.progress.filter(|_| view.phase == AppUpdatePhase::Downloading);
    if done.is_none() && words.is_none() {
        return None;
    }
    Some(
        div()
            .w_full()
            .max_w(px(480.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(done.map(|done| strip(done as f32, px(18.0))))
            .children(words.map(|words| {
                div()
                    .text_size(px(15.0))
                    .line_height(px(20.0))
                    .text_color(theme::palette().text_tertiary)
                    .child(words)
            }))
            .into_any_element(),
    )
}

pub fn mandatory(view: &AppUpdateView, focus: &FocusHandle, window: &mut Window, cx: &mut App) -> AnyElement {
    let reason = localized(&view.reason).to_owned();
    let lead = if reason.is_empty() {
        t!("appUpdate:mandatoryLead", version = view.version)
    } else {
        reason
    };
    let installing = view.installing;
    let install = if installing {
        working(button_words(view), ButtonSize::Large)
    } else {
        Button::new("app-update-install", button_words(view))
            .variant(ButtonVariant::Solid)
            .size(ButtonSize::Large)
            .on_click(|_, _, cx| press(cx))
            .into_any_element()
    };
    let notes = view.has_notes_page.then(|| {
        quiet_link("app-update-notes", t!("appUpdate:whatsNew"), |_, cx| {
            act(AppUpdateAction::OpenNotes, cx)
        })
        .into_any_element()
    });
    let mut actions = vec![install];
    actions.extend(notes);
    let scene = GreatScene {
        title: t!("appUpdate:mandatoryTitle").into(),
        lines: std::iter::once(lead).chain(channel_hint(view)).collect(),
        actions,
        below: advance(view),
    };
    great_scene(scene, window, cx)
        .id("app-update-mandatory")
        .occlude()
        .track_focus(focus)
        .on_scroll(|_, _, cx| cx.stop_propagation())
        .on_key_down(move |event: &KeyDownEvent, _, cx| {
            cx.stop_propagation();
            let key = event.keystroke.key.as_str();
            if matches!(key, "enter" | "space") && !installing {
                press(cx);
            }
        })
        .into_any_element()
}
