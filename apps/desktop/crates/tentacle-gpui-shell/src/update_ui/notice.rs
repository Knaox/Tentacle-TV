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
use super::words::{
    button_words, channel_hint, from_testflight, localized, phase_words, preparing_words, release_words,
};
use super::{act, installed, press};

/// La référence ne montre que les quatre premières nouveautés.
const NOTE_LINES: usize = 4;

fn title_of(view: &AppUpdateView) -> String {
    if from_testflight(view) {
        return t!("appUpdate:testflightTitle", version = release_words(&view.version));
    }
    match (view.level, view.code) {
        (AppUpdateLevel::Mandatory, "mandatory-waiting") => t!("appUpdate:mandatoryWaitingTitle"),
        (AppUpdateLevel::Mandatory, _) => t!("appUpdate:mandatoryTitle"),
        (AppUpdateLevel::Important, _) => t!("appUpdate:importantTitle", version = view.version),
        (AppUpdateLevel::Normal, _) => t!("appUpdate:normalTitle", version = view.version),
    }
}

fn body_of(view: &AppUpdateView) -> String {
    // La pose : dite en entier (« Redémarrage… » seul ne disait pas ce qui se passait).
    if view.installing && view.phase == AppUpdatePhase::Applying {
        return t!("appUpdate:applyingBody", version = view.version);
    }
    if let Some(phase) = phase_words(view).filter(|_| view.installing) {
        return phase;
    }
    // Connue mais pas encore prête : l'avis paraît quand même, et dit qu'elle se prépare (la jauge
    // suit le téléchargement) — 05/12, il venait trop tard.
    if view.code == "preparing" {
        return preparing_words(view);
    }
    if from_testflight(view) {
        return t!("appUpdate:testflightBody");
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

/// La croix d'un avis.
fn close_button(id: &'static str, on_click: impl Fn(&mut gpui::App) + 'static) -> AnyElement {
    div()
        .id(id)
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
        .on_click(move |_, _, cx| on_click(cx))
        .into_any_element()
}

/// Le cadre de l'avis : le rond de l'icône, le texte, la croix, puis ce qui prend toute la largeur.
fn toast(badge: Div, head: Div, close: Option<AnyElement>, wide: Vec<AnyElement>) -> Div {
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
                .child(badge)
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
    let close = view
        .can_postpone
        .then(|| close_button("app-update-close", |cx| act(AppUpdateAction::Later, cx)));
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
    // Un build de test : le retour à la version stable, à part et plus discret que l'action (K-13).
    if view.stable_exit && !view.installing {
        let exit = skin::store_chip(
            "app-update-stable",
            t!("appUpdate:installStable"),
            t!("appUpdate:installStableTitle"),
            |_, _, cx| act(AppUpdateAction::OpenStable, cx),
        );
        wide.push(div().flex().child(exit).into_any_element());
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
    // Pendant l'installation : ni réglage ni page, l'app redémarre.
    if (normal || view.has_notes_page) && !view.installing {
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
        .child(toast(skin::badge(warn, false), head, close, wide))
        .into_any_element()
}

/// « Mise à jour installée » : le premier lancement du paquet qui vient d'être posé — dit une fois,
/// retiré seul. `build` : 0 quand le paquet n'en porte pas.
pub fn installed(version: &str, build: u64) -> AnyElement {
    let body = if build > 0 {
        t!("appUpdate:installedBodyBuild", version = version, build = build)
    } else {
        t!("appUpdate:installedBody", version = version)
    };
    let head = div()
        .child(skin::title(t!("appUpdate:installedTitle")))
        .child(skin::body(body));
    let close = close_button("app-update-installed-close", installed::dismiss);
    div()
        .absolute()
        .inset_0()
        .child(toast(skin::done_badge(), head, Some(close), Vec::new()))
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
        .child(toast(
            skin::badge(true, false),
            head,
            None,
            vec![ack.into_any_element()],
        ))
        .into_any_element()
}
