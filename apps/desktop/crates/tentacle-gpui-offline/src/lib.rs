//! LE HORS LIGNE DES FILMS du bureau GPUI (`apps/web/src/downloads/` de la référence) : le moteur
//! ouvert sur la base de l'appareil (il tire lui-même les médias), puis la page des titres gardés
//! (`/downloads`) et les fiches hors ligne (`/offline/*`). La base, la file, les reprises et les
//! règles sont celles du MOTEUR (`tentacle-core` `offline/`) ; la feuille « garder hors ligne »
//! vit sur la fiche (`tentacle-gpui-detail`), qui demande au moteur sans passer par ici.
use std::path::PathBuf;

use gpui::App;
use tentacle_gpui_kit::engine;

mod ask;
pub mod catalog;
pub mod driver;
mod format;
pub mod keep;
pub mod pages;
mod queue;
/// « Retirer de cet appareil » d'une fiche ou d'une carte (M-14), par son action nommée.
pub mod remove;
/// Les réglages des titres gardés (emplacement, espace, arrière-plan), dessinés par `comptes`.
pub mod settings;
pub mod settings_controls;

/// À appeler une fois par le binaire : le moteur s'ouvre pour la vie de l'app, sur le dossier de
/// données de l'appareil (`tentacle-local.db`, `downloads/` — les mêmes que sous CEF).
pub fn init(cx: &mut App, data_dir: PathBuf) {
    keep::init(cx);
    remove::init(cx);
    pages::init(cx);
    catalog::init(cx);
    provide_settings(cx);
    // Un essai d'écran, sans réseau : rien à ouvrir.
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    // Le moteur est posé par la coquille, APRÈS les `init` des zones : la tâche le prend une fois
    // l'app lancée.
    cx.spawn(async move |cx| {
        let client = cx.update(|cx| engine::client(cx));
        driver::drive(client, data_dir, cx);
    })
    .detach();
}

/// Les contrôles des trois lignes de Réglages › Téléchargements (REC-13) : la page des réglages
/// (`comptes`) les demande par `settings_slot::render` — `<id>` sous la phrase, `<id>.trailing` à droite.
fn provide_settings(cx: &mut App) {
    use tentacle_gpui_kit::settings_slot;
    settings_slot::provide(cx, "downloadsLocation", |_, cx| {
        Some(settings_controls::controls(cx).read(cx).location())
    });
    settings_slot::provide(cx, "downloadsLocation.trailing", |_, cx| {
        let controls = settings_controls::controls(cx);
        controls.update(cx, |controls, cx| controls.change_button(cx))
    });
    settings_slot::provide(cx, "downloadsSpace", |_, cx| {
        Some(settings_controls::controls(cx).read(cx).space())
    });
    settings_slot::provide(cx, "downloadsBackground.trailing", |_, cx| {
        Some(settings_controls::DownloadsControls::background(cx))
    });
}
