//! « À propos » › MISES À JOUR : où en est cette installation, et « Rechercher une mise à jour »
//! (`AppUpdateAction::Check`). La ligne d'état dit ce que le moteur en sait (`AppUpdateView::check`),
//! mot pour mot ; une recherche et une préparation se MONTRENT (l'anneau, puis l'avancement) —
//! l'avis de la coquille prend la suite dès que la copie est prête. Un paquet sans flux (un binaire
//! de développement) le dit, sans bouton.
use gpui::{App, Div, Pixels, div, prelude::*, px};
use tentacle_client::{AppUpdateAction, AppUpdateButton, AppUpdateIntent, AppUpdatePhase, AppUpdateView};
use tentacle_gpui_kit::components::{Button, ButtonSize, panel, spinner};
use tentacle_gpui_kit::{engine, t, theme};

use super::{heading, prose};

/// L'app prépare elle-même la version trouvée (téléchargement, contrôle, mise en place).
fn preparing(view: &AppUpdateView) -> bool {
    view.available
        && view.action == AppUpdateButton::Install
        && matches!(
            view.phase,
            AppUpdatePhase::Downloading | AppUpdatePhase::Verifying | AppUpdatePhase::Staging
        )
}

/// Une recherche ou une préparation est en cours : l'anneau tourne, le bouton attend.
fn working(view: &AppUpdateView) -> bool {
    view.check == "checking" || preparing(view)
}

/// La ligne d'état.
fn status_words(view: &AppUpdateView) -> String {
    if preparing(view) {
        return match view.phase {
            AppUpdatePhase::Downloading => {
                let percent = (view.progress.unwrap_or(0.0) * 100.0).round() as u32;
                t!("appUpdate:phaseDownloading", percent = percent)
            }
            AppUpdatePhase::Verifying => t!("appUpdate:phaseVerifying"),
            _ => t!("appUpdate:phaseStaging"),
        };
    }
    match view.check {
        "checking" => t!("appUpdate:checking"),
        "available" => t!("appUpdate:checkAvailable", version = view.version),
        "offline" => t!("appUpdate:checkOffline"),
        "refused" => t!("appUpdate:checkRefused"),
        "upToDate" => t!("appUpdate:checkUpToDate"),
        "rolledBack" => t!("appUpdate:checkRolledBack"),
        "disabled" => t!("appUpdate:checkDisabled"),
        _ => t!("appUpdate:checkIdle"),
    }
}

/// Dit au moteur de relire le flux ; sa réponse revient par l'évènement de la vue.
fn check(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let action = AppUpdateAction::Check;
        let _ = client.ask(AppUpdateIntent::Act { action }).await;
    })
    .detach();
}

/// « Rechercher une mise à jour » ; retenu pendant une recherche ou une préparation.
fn check_button(view: &AppUpdateView) -> Button {
    let label = if view.check == "checking" {
        t!("appUpdate:checking")
    } else {
        t!("appUpdate:check")
    };
    Button::new("about.update.check", label)
        .size(ButtonSize::Small)
        .disabled(working(view))
        .on_click(|_, _, cx| check(cx))
}

/// La section : le titre, la ligne d'état (avec l'anneau quand ça travaille), le bouton.
pub fn section(view: &AppUpdateView, width: Pixels) -> Div {
    let p = theme::palette();
    let status = div()
        .min_w_0()
        .flex_1()
        .flex()
        .items_center()
        .gap(px(10.0))
        .children(working(view).then(|| spinner("about.update.wait", px(16.0), p.text_secondary)))
        .child(prose(status_words(view)).min_w_0());
    div().child(heading(t!("appUpdate:aboutUpdates"), width)).child(
        panel()
            .px(px(22.0))
            .py(px(16.0))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(14.0))
            .child(status)
            .children(view.enabled.then(|| check_button(view))),
    )
}

#[cfg(test)]
mod tests {
    use tentacle_client::{
        AppUpdateButton, AppUpdateLevel, AppUpdateLocalized, AppUpdatePhase, AppUpdatePrompt, AppUpdateView,
        InstallChannel,
    };

    use super::{preparing, working};

    fn view(check: &'static str) -> AppUpdateView {
        AppUpdateView {
            enabled: true,
            current: "1.50.0+1537655".to_owned(),
            prompt: AppUpdatePrompt::None,
            level: AppUpdateLevel::Normal,
            action: AppUpdateButton::Install,
            install: InstallChannel::SelfReplace,
            version: String::new(),
            notes: AppUpdateLocalized::default(),
            reason: AppUpdateLocalized::default(),
            has_notes_page: false,
            phase: AppUpdatePhase::Idle,
            progress: None,
            retrying: false,
            installing: false,
            can_postpone: true,
            stable_exit: false,
            available: false,
            check,
            rolled_back: String::new(),
            quiet: false,
            beta_offered: false,
            beta: false,
            code: "",
        }
    }

    #[test]
    fn a_search_shows_as_work_and_a_settled_answer_does_not() {
        assert!(working(&view("checking")));
        for settled in ["idle", "upToDate", "offline", "refused", "rolledBack", "disabled"] {
            assert!(!working(&view(settled)), "{settled}");
        }
    }

    #[test]
    fn a_found_version_shows_as_work_only_while_the_app_prepares_it() {
        let mut found = view("available");
        (found.available, found.version) = (true, "1.50.0+1537684".to_owned());
        for phase in [
            AppUpdatePhase::Downloading,
            AppUpdatePhase::Verifying,
            AppUpdatePhase::Staging,
        ] {
            found.phase = phase;
            assert!(preparing(&found) && working(&found));
        }
        // Prête : l'avis de la coquille a la main, plus rien ne tourne ici.
        found.phase = AppUpdatePhase::Ready;
        assert!(!working(&found));
        // Une boutique met à jour à notre place : rien à préparer.
        (found.phase, found.action) = (AppUpdatePhase::Downloading, AppUpdateButton::OpenStore);
        assert!(!working(&found));
    }
}
