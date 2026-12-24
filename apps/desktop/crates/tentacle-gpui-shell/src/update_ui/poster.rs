//! LES AVIS des mises à jour, à l'affiche : le numéro en très grand, la mascotte à côté, l'avancement en ruban, ce
//! qu'il y a de neuf. L'avis discret d'une normale (« Plus tard » : plus jamais pour cette version), celui qui insiste
//! d'une importante (« Plus tard » : rappel le lendemain), l'obligatoire qui ne peut pas encore bloquer, « Mise à
//! jour annulée », « Mise à jour installée ». La place, la plaque et la croix sont à `kit::notice`.
use gpui::{AnyElement, App, Div, SharedString, Window, div, prelude::*, px};
use tentacle_client::{AppUpdateAction, AppUpdateLevel, AppUpdatePhase, AppUpdatePrompt, AppUpdateView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, TitleSize, spinner, title};
use tentacle_gpui_kit::icons::{Icon, mascot};
use tentacle_gpui_kit::notice::{Notice, Weight, quiet_link, strip};
use tentacle_gpui_kit::{route, t, theme};

use super::words::{
    button_words, channel_hint, from_testflight, localized, phase_words, preparing_words, release_words,
};
use super::{act, installed as fresh_install, press};

/// La référence ne montre que les quatre premières nouveautés.
const NOTE_LINES: usize = 4;
const PAD: f32 = 20.0;
/// Le numéro : le plus grand texte de l'avis.
const NUMBER: f32 = 92.0;
const MASCOT: f32 = 124.0;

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
    // Connue mais pas encore prête : l'avis paraît quand même, et dit qu'elle se prépare (le ruban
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

/// Le numéro seul, sans son build : « 1.53.0+1538123 » s'affiche 1.53.0.
fn number(version: &str) -> &str {
    version.split('+').next().unwrap_or(version)
}

/// Le haut de l'affiche : le numéro, la mascotte qui regarde par-dessus, ce qui se passe, et une phrase.
fn head(version: &str, said: String, body: String, cx: &mut App) -> Div {
    let p = theme::palette();
    div()
        .relative()
        .child(
            div()
                .absolute()
                .top(px(-8.0))
                .right(px(20.0))
                .child(mascot(px(MASCOT), cx)),
        )
        .child(
            title(SharedString::from(number(version).to_owned()), TitleSize::D1)
                .points(px(NUMBER))
                .max_width(px(250.0))
                .color(p.accent),
        )
        .child(
            div()
                .mt(px(12.0))
                // La mascotte descend jusqu'ici : un titre long passe à la ligne avant elle.
                .pr(px(116.0))
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(18.0))
                .line_height(px(23.0))
                .font_weight(theme::WEIGHT_650)
                .child(said),
        )
        .child(paragraph(body).mt(px(4.0)))
}

fn paragraph(text: String) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_secondary)
        .child(text)
}

/// Le ruban de l'avancement, et son compte.
fn progress(done: f32) -> Div {
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(div().flex_1().child(strip(done, px(10.0))))
        .child(
            div()
                .min_w(px(38.0))
                .text_right()
                .text_size(px(14.0))
                .font_weight(theme::WEIGHT_650)
                .child(format!("{} %", (done * 100.0).round() as u32)),
        )
}

fn news(lines: Vec<String>) -> Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .gap(px(5.0))
        .max_h(px(132.0))
        .overflow_hidden()
        .children(lines.into_iter().map(|line| {
            div()
                .flex()
                .gap(px(10.0))
                .child(
                    div()
                        .mt(px(7.0))
                        .size(px(5.0))
                        .flex_none()
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.accent),
                )
                .child(paragraph(line).min_w_0())
        }))
}

/// L'installation est en route : un anneau tourne, il n'y a plus rien à presser.
pub(super) fn working(words: String, size: ButtonSize) -> AnyElement {
    let p = theme::palette();
    let (ring, text) = if size == ButtonSize::Large {
        (24.0, 17.0)
    } else {
        (18.0, 15.0)
    };
    div()
        .h(px(if size == ButtonSize::Large { 52.0 } else { 36.0 }))
        .flex()
        .items_center()
        .gap(px(12.0))
        .child(spinner("app-update-working", px(ring), p.accent))
        .child(div().text_size(px(text)).font_weight(theme::WEIGHT_650).child(words))
        .into_any_element()
}

/// L'affiche entière d'une mise à jour.
fn poster(view: &AppUpdateView, cx: &mut App) -> AnyElement {
    let normal = view.prompt == AppUpdatePrompt::Propose;
    let downloaded = view.progress.filter(|_| view.phase == AppUpdatePhase::Downloading);
    let lines = note_lines(localized(&view.notes));
    let main = if view.installing {
        working(button_words(view), ButtonSize::Small)
    } else {
        Button::new("app-update-install", button_words(view))
            .variant(ButtonVariant::Solid)
            .size(ButtonSize::Small)
            .on_click(|_, _, cx| press(cx))
            .into_any_element()
    };
    let later = view.can_postpone.then(|| {
        Button::new("app-update-later", t!("appUpdate:later"))
            .size(ButtonSize::Small)
            .on_click(|_, _, cx| act(AppUpdateAction::Later, cx))
    });
    // Un build de test : le retour à la version stable, à part et plus discret que l'action (K-13).
    let stable = (view.stable_exit && !view.installing).then(|| {
        Button::new("app-update-stable", t!("appUpdate:installStable"))
            .icon(Icon::AppStoreLogoBold)
            .size(ButtonSize::Small)
            .title(t!("appUpdate:installStableTitle"))
            .on_click(|_, _, cx| act(AppUpdateAction::OpenStable, cx))
    });
    // Pendant l'installation : ni réglage ni page, l'app redémarre.
    let links = ((normal || view.has_notes_page) && !view.installing).then(|| {
        div()
            .flex()
            .flex_wrap()
            .gap(px(18.0))
            .children(view.has_notes_page.then(|| {
                quiet_link("app-update-notes", t!("appUpdate:whatsNew"), |_, cx| {
                    act(AppUpdateAction::OpenNotes, cx)
                })
            }))
            .children(normal.then(|| {
                quiet_link("app-update-quiet", t!("appUpdate:quietLabel"), |_, cx| {
                    act(AppUpdateAction::SetQuiet { on: true }, cx)
                })
            }))
    });
    div()
        .p(px(PAD))
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(head(&view.version, title_of(view), body_of(view), cx))
        .children(downloaded.map(|done| progress(done as f32)))
        .children((!lines.is_empty()).then(|| news(lines)))
        .children(channel_hint(view).map(paragraph))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(main)
                .children(later)
                .children(stable),
        )
        .children(links)
        .into_any_element()
}

pub fn update(view: AppUpdateView) -> Notice {
    let weight = match view.level {
        AppUpdateLevel::Mandatory => Weight::Blocking,
        AppUpdateLevel::Important => Weight::Warning,
        AppUpdateLevel::Normal => Weight::Info,
    };
    let postponed = view.can_postpone;
    let notice =
        Notice::new("app-update", weight, Icon::DownloadSimple).poster(move |_: &mut Window, cx| poster(&view, cx));
    if postponed {
        notice.close(|_, cx| act(AppUpdateAction::Later, cx))
    } else {
        notice
    }
}

/// « Mise à jour installée » : le premier lancement du paquet qui vient d'être posé — dit une fois,
/// retiré seul. `build` : 0 quand le paquet n'en porte pas.
pub fn installed(version: &'static str, build: u64) -> Notice {
    let news = |cx: &mut App| {
        fresh_install::dismiss(cx);
        route::navigate("/whats-new", cx);
    };
    Notice::new("app-update-installed", Weight::Done, Icon::Check)
        .poster(move |_, cx| {
            let body = if build > 0 {
                t!("appUpdate:installedBodyBuild", version = version, build = build)
            } else {
                t!("appUpdate:installedBody", version = version)
            };
            div()
                .p(px(PAD))
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(head(version, t!("appUpdate:installedTitle"), body, cx))
                .child(
                    div().flex().child(
                        Button::new("app-update-news", t!("mueSettings:about.news"))
                            .variant(ButtonVariant::Solid)
                            .size(ButtonSize::Small)
                            .icon(Icon::Sparkle)
                            .on_click(move |_, _, cx| news(cx)),
                    ),
                )
                .into_any_element()
        })
        .close(|_, cx| fresh_install::dismiss(cx))
}

/// « Mise à jour annulée » : la nouvelle version n'a pas démarré, l'ancienne est revenue.
pub fn rolled_back(version: &str) -> Notice {
    Notice::new("app-update-back", Weight::Warning, Icon::ArrowCounterClockwise)
        .title(t!("appUpdate:rolledBackTitle"))
        .line(t!("appUpdate:rolledBackBody", version = version))
        .primary(t!("appUpdate:understood"), |_, cx| {
            act(AppUpdateAction::DismissRollback, cx)
        })
}
