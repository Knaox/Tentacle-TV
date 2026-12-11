//! Les MISES À JOUR du bureau dans Réglages › Cet appareil, HORS catalogue (le catalogue est tenu à
//! l'identique du web, qui n'a pas ces réglages), à côté de « Vider le cache ». Leurs interrupteurs
//! viennent de la coquille (`update_ui/switches.rs`) ; une fente vide (choix non offert) ne montre
//! rien :
//!
//! - « Ne plus m'informer des mises à jour » (H-21, `erreurs`) ;
//! - « Recevoir les versions bêta » (11/12) : un paquet dont le flux a un frère (Linux).

use gpui::{App, Window};
use tentacle_gpui_kit::{settings_slot, t};

use super::group::SettingRow;

pub(super) fn rows(only: Option<&str>, window: &mut Window, cx: &mut App) -> Vec<SettingRow> {
    let scope = (only != Some("device")).then(|| "device".to_owned());
    let lines = [
        (
            "appUpdateQuiet",
            t!("appUpdate:quietLabel"),
            t!("appUpdate:quietDescription"),
        ),
        (
            "appUpdateBeta",
            t!("about:updatesBetaLabel"),
            t!("about:updatesBetaDescription"),
        ),
    ];
    lines
        .into_iter()
        .filter_map(|(id, label, description)| {
            let toggle = settings_slot::render(&format!("{id}.trailing"), window, cx)?;
            Some(SettingRow {
                id: id.to_owned(),
                label: label.into(),
                description: description.into(),
                scope: scope.clone(),
                trailing: Some(toggle),
                control: None,
            })
        })
        .collect()
}
