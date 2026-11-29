//! Les AVIS des mises à jour : en bas à droite (368 de large, à 20 des bords), sans voler le focus —
//! l'avis discret d'une normale (« Mettre à jour », « Plus tard » : plus jamais pour cette version),
//! l'avis qui insiste d'une importante (« Plus tard » : rappel le lendemain), l'obligatoire qui ne
//! peut pas encore bloquer, et « Mise à jour annulée ». Repris du bureau Rust d'avant
//! (`screens-ensemble/app_update/notice.rs`).
use gpui::{AnyElement, Div, div, prelude::*, px};
use tentacle_client::{AppUpdateAction, AppUpdateLevel, AppUpdatePhase, AppUpdatePrompt, AppUpdateView};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{t, theme};

use super::skin::{self, FG_2, FG_3};
use super::words::{button_words, channel_hint, localized, phase_words};
use super::{act, press};

/// La référence ne montre que les quatre premières nouveautés.
const NOTE_LINES: usize = 4;

fn title_of(view: &AppUpdateView) -> String {
    match (view.level, view.code) {
        (AppUpdateLevel::Mandatory, "mandatory-waiting") => t!("appUpdate:mandatoryWaitingTitle"),
        (AppUpdateLevel::Mandatory, _) => t!("appUpdate:mandatoryTitle"),
        (AppUpdateLevel::Important, _) => t!("appUpdate:importantTitle", version = view.version),
        (AppUpdateLevel::Normal, _) => t!("appUpdate:normalTitle", version = view.version),
    }
}

fn body_of(view: &AppUpdateView) -> String {
    if let Some(phase) = phase_words(view).filter(|_| view.installing) {
        return phase;
    }
    match (view.code, view.level) {
        ("mandatory-waiting", _) => t!("appUpdate:mandatoryWaitingBody", version = view.version),
        ("no-asset", _) => t!("appUpdate:noArchiveBody", version = view.version),
        ("store-pending", _) => t!("appUpdate:storePendingBody", version = view.version),
        (_, AppUpdateLevel::Normal) => t!("appUpdate:normalBody"),
        _ => t!("appUpdate:importantBody"),
    }
}

/// Les nouveautés du manifeste, une par ligne, sans leur puce.
fn note_lines(notes: &str) -> Vec<String> {
    notes
        .lines()
        .map(|line| line.trim().trim_start_matches(['•', '-', '*']).trim().to_owned())
        .filter(|line| !line.is_empty())
        .take(NOTE_LINES)
        .collect()
}

/// Le cadre de l'avis : l'icône, le texte, la croix, puis ce qui prend toute la largeur.
fn toast(warn: bool, head: Div, close: Option<AnyElement>, wide: Vec<AnyElement>) -> Div {
    skin::panel()
        .absolute()
        .right(px(20.0))
        .bottom(px(20.0))
        .w(px(368.0))
        .rounded(px(20.0))
        .px(px(16.0))
        .pt(px(16.0))
        .pb(px(14.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .occlude()
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.0))
                .child(skin::badge(warn, false))
                .child(head.flex_1().min_w_0())
                .children(close),
        )
        .children(wide)
}

pub fn update_notice(view: &AppUpdateView) -> AnyElement {
    let normal = view.prompt == AppUpdatePrompt::Propose;
    let head = div()
        .child(skin::title(title_of(view)))
        .child(skin::body(body_of(view)));
    let close = view.can_postpone.then(|| {
        div()
            .id("app-update-close")
            .title(t!("common:close"))
            .size(px(32.0))
            .mt(px(-4.0))
            .mr(px(-4.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .cursor_pointer()
            .hover(|style| style.bg(tentacle_gpui_kit::theme::hex_alpha(0xFFFFFF, 0.09)))
            .child(icon(Icon::XBold, px(14.0), FG_2))
            .on_click(|_, _, cx| act(AppUpdateAction::Later, cx))
            .into_any_element()
    });
    let mut wide: Vec<AnyElement> = Vec::new();
    if let Some(done) = view.progress.filter(|_| view.phase == AppUpdatePhase::Downloading) {
        wide.push(skin::gauge((done * 100.0).round() as u32).into_any_element());
    }
    let lines = note_lines(localized(&view.notes));
    if !lines.is_empty() {
        let rows = lines.into_iter().map(|line| {
            div()
                .flex()
                .gap(px(6.0))
                .child(div().flex_none().text_color(FG_3).child("•"))
                .child(div().min_w_0().child(line))
        });
        let list = div()
            .flex()
            .flex_col()
            .gap(px(4.0))
            .max_h(px(120.0))
            .overflow_hidden()
            .rounded(px(12.0))
            .bg(tentacle_gpui_kit::theme::hex(0x1B1B1E))
            .px(px(12.0))
            .py(px(10.0))
            .text_color(FG_2)
            .children(rows);
        wide.push(list.into_any_element());
    }
    if let Some(hint) = channel_hint(view) {
        wide.push(skin::body(hint).into_any_element());
    }
    let mut buttons = div().flex().flex_wrap().items_center().justify_end().gap(px(8.0));
    if view.can_postpone {
        buttons = buttons.child(skin::pill(
            "app-update-later",
            t!("appUpdate:later"),
            false,
            false,
            false,
            |_, _, cx| act(AppUpdateAction::Later, cx),
        ));
    }
    buttons = buttons.child(skin::pill(
        "app-update-install",
        button_words(view),
        true,
        false,
        view.installing,
        |_, _, cx| press(cx),
    ));
    wide.push(buttons.into_any_element());
    if normal || view.has_notes_page {
        let mut links = div().flex().flex_wrap().justify_between().gap(px(12.0));
        if normal {
            links = links.child(skin::link(
                "app-update-quiet",
                t!("appUpdate:quietLabel"),
                |_, _, cx| act(AppUpdateAction::SetQuiet { on: true }, cx),
            ));
        }
        if view.has_notes_page {
            links = links.child(skin::link("app-update-notes", t!("appUpdate:whatsNew"), |_, _, cx| {
                act(AppUpdateAction::OpenNotes, cx)
            }));
        }
        wide.push(links.into_any_element());
    }
    let warn = view.level == AppUpdateLevel::Mandatory;
    div()
        .absolute()
        .inset_0()
        .child(toast(warn, head, close, wide))
        .into_any_element()
}

/// « Mise à jour annulée » : la nouvelle version n'a pas démarré, l'ancienne est revenue.
pub fn rolled_back(version: &str) -> AnyElement {
    let head = div()
        .child(skin::title(t!("appUpdate:rolledBackTitle")))
        .child(skin::body(t!("appUpdate:rolledBackBody", version = version)));
    let ack = div().flex().justify_end().child(skin::pill(
        "app-update-ack",
        t!("appUpdate:understood"),
        true,
        false,
        false,
        |_, _, cx| act(AppUpdateAction::DismissRollback, cx),
    ));
    div()
        .absolute()
        .inset_0()
        .child(toast(true, head, None, vec![ack.into_any_element()]))
        .into_any_element()
}
