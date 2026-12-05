//! Les MOTS d'un état de mise à jour (repris du bureau Rust d'avant, `screens-ensemble/app_update/words.rs`) : l'avancement, le libellé du bouton, et ce que
//! l'écran explique quand l'app ne se remplace pas elle-même.

use tentacle_client::{AppUpdateButton, AppUpdateLocalized, AppUpdatePhase, AppUpdateView, InstallChannel};
use tentacle_core::app_update::store_origin::TESTFLIGHT;
use tentacle_gpui_kit::i18n::{Lang, current_lang};
use tentacle_gpui_kit::t;

/// Le texte du manifeste dans la langue de l'interface (l'autre langue en repli).
pub fn localized(text: &AppUpdateLocalized) -> &str {
    let (wanted, other) = match current_lang() {
        Lang::Fr => (&text.fr, &text.en),
        Lang::En => (&text.en, &text.fr),
    };
    if wanted.is_empty() { other } else { wanted }
}

/// Où en est la préparation, en mots ; rien quand il n'y a rien à dire.
pub fn phase_words(view: &AppUpdateView) -> Option<String> {
    if view.action != AppUpdateButton::Install {
        return None;
    }
    Some(match view.phase {
        AppUpdatePhase::Idle => return None,
        AppUpdatePhase::Downloading => {
            let percent = (view.progress.unwrap_or(0.0) * 100.0).round() as u32;
            t!("appUpdate:phaseDownloading", percent = percent)
        }
        AppUpdatePhase::Verifying => t!("appUpdate:phaseVerifying"),
        AppUpdatePhase::Staging => t!("appUpdate:phaseStaging"),
        AppUpdatePhase::Ready => t!("appUpdate:phaseReady"),
        AppUpdatePhase::Applying => t!("appUpdate:phaseApplying"),
        AppUpdatePhase::Failed => t!("appUpdate:phaseFailed"),
    })
}

/// La copie se prépare encore (l'avis paraît sans l'attendre) : « Préparation… », la jauge dit le
/// téléchargement ; un essai manqué, « Nouvel essai… ».
pub fn preparing_words(view: &AppUpdateView) -> String {
    match view.phase {
        AppUpdatePhase::Verifying => t!("appUpdate:phaseVerifying"),
        AppUpdatePhase::Failed => t!("appUpdate:phaseFailed"),
        _ => t!("appUpdate:phaseStaging"),
    }
}

/// Une installation de TEST d'Apple : TestFlight la met à jour (le moteur l'a dit, K-13).
pub fn from_testflight(view: &AppUpdateView) -> bool {
    matches!(&view.install, InstallChannel::Store { store } if store == TESTFLIGHT)
}

/// Le nom d'une sortie à l'écran : « 1.50.0+1538123 » se lit « 1.50.0 (build 1538123) ».
pub fn release_words(release: &str) -> String {
    match release.split_once('+') {
        Some((version, build)) => t!("appUpdate:buildLabel", version = version, build = build),
        None => release.to_owned(),
    }
}

/// Le libellé du bouton, d'après ce qu'il fait.
pub fn button_words(view: &AppUpdateView) -> String {
    match view.action {
        AppUpdateButton::OpenStore if from_testflight(view) => t!("appUpdate:openTestFlight"),
        AppUpdateButton::OpenStore => t!("appUpdate:openStore"),
        AppUpdateButton::Explain => t!("appUpdate:howTo"),
        _ if view.installing => t!("appUpdate:updating"),
        _ => t!("appUpdate:update"),
    }
}

/// Ce que l'écran explique quand le bouton n'installe pas lui-même.
pub fn channel_hint(view: &AppUpdateView) -> Option<String> {
    Some(match (&view.install, view.action) {
        (_, AppUpdateButton::Install | AppUpdateButton::None) => return None,
        // TestFlight : le corps de l'avis le dit déjà.
        (InstallChannel::Store { store }, _) if store == TESTFLIGHT => return None,
        (InstallChannel::Store { store }, _) => {
            let name = if store == "microsoft-store" {
                t!("appUpdate:storeMicrosoft")
            } else {
                t!("appUpdate:storeMac")
            };
            t!("appUpdate:storeHint", store = name)
        }
        (InstallChannel::PackageManager { format }, _) => t!("appUpdate:packageHint", format = format),
        (InstallChannel::Manual { why }, _) => match why.as_str() {
            "translocated" => t!("appUpdate:manualTranslocated"),
            "read-only-volume" | "not-writable" => t!("appUpdate:manualReadOnly"),
            _ => t!("appUpdate:manualHint"),
        },
        (InstallChannel::SelfReplace, _) => t!("appUpdate:manualHint"),
    })
}
