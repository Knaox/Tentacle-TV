//! L'ÉCRAN PLEIN d'une mise à jour OBLIGATOIRE : l'app ne s'utilise plus tant qu'elle n'est pas à
//! jour. Un voile dense sur toute la fenêtre (il prend tout le pointeur et la molette), le panneau
//! au centre, le focus dedans : toute touche est avalée, Entrée et Espace valent le bouton (les
//! règles de `updateLockRules.ts`). Il dit POURQUOI (la raison du manifeste signé) et offre le
//! bouton du canal. Repris du bureau Rust d'avant (`screens-ensemble/app_update/mandatory.rs`).
use gpui::{AnyElement, FocusHandle, KeyDownEvent, div, prelude::*, px};
use tentacle_client::{AppUpdateAction, AppUpdatePhase, AppUpdateView};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::hex_alpha;

use super::skin::{self, FG_3};
use super::words::{button_words, channel_hint, localized, phase_words};
use super::{act, press};

pub fn mandatory(view: &AppUpdateView, focus: &FocusHandle) -> AnyElement {
    let reason = localized(&view.reason).to_owned();
    let body = if reason.is_empty() {
        t!("appUpdate:mandatoryLead", version = view.version)
    } else {
        reason
    };
    // La jauge ne vaut que pendant le téléchargement (la référence la retire une fois la copie prête).
    let percent = view
        .progress
        .filter(|_| view.phase == AppUpdatePhase::Downloading)
        .map(|done| (done * 100.0).round() as u32);
    let phase = match percent {
        Some(percent) => Some(skin::gauge(percent).into_any_element()),
        None => phase_words(view)
            .filter(|_| view.phase != AppUpdatePhase::Ready)
            .map(|words| {
                div()
                    .text_size(px(12.0))
                    .text_color(FG_3)
                    .child(words)
                    .into_any_element()
            }),
    };
    let installing = view.installing;
    let panel = skin::panel()
        .w(px(460.0))
        .rounded(px(24.0))
        .p(px(24.0))
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.0))
                .child(skin::badge(true, true))
                .child(skin::title(t!("appUpdate:mandatoryTitle")).mb_0().text_size(px(18.0))),
        )
        .child(skin::body(body))
        .children(channel_hint(view).map(skin::body))
        .children(phase)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap(px(8.0))
                .child(skin::pill(
                    "app-update-install",
                    button_words(view),
                    true,
                    true,
                    installing,
                    |_, _, cx| press(cx),
                )),
        )
        .children(view.has_notes_page.then(|| {
            div()
                .flex()
                .child(skin::link("app-update-notes", t!("appUpdate:whatsNew"), |_, _, cx| {
                    act(AppUpdateAction::OpenNotes, cx)
                }))
        }));
    div()
        .id("app-update-mandatory")
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(hex_alpha(0x000000, 0.78))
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
        .child(panel)
        .into_any_element()
}
