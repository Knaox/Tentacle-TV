//! La COQUILLE du bureau GPUI : elle démarre le moteur, ouvre la fenêtre (la colonne, le retour, l'hôte
//! de page, les transitions) et suit les routes que les zones ont posées dans le kit.
//!
//! Une zone ne dépend JAMAIS de cette crate : ce qu'une page emploie de la coquille (le défilement
//! de page) lui arrive par le kit ou par ce que la coquille range autour d'elle.
//!
//! Session `socle` (vague 4).

mod account_face;
mod account_faces;
mod account_menu;
mod account_menu_entries;
mod account_menu_rows;
mod account_sign_out;
mod admin_message;
mod app;
mod avatar_offline;
#[cfg(windows)]
mod background_windows;
mod bar_editor;
mod bar_editor_lift;
mod bar_editor_panel;
mod bar_editor_rows;
mod bench;
mod calm;
mod column;
mod comeback;
mod covered;
mod debug;
mod double_press;
mod engine_boot;
mod exit;
mod frame_trace;
mod gallery;
mod gallery_controls;
mod gallery_mue;
mod glass;
mod host;
pub mod journal;
pub mod launch;
mod live_watch;
mod main_window;
pub mod menus;
mod migration_screen;
mod nav_clock;
mod nav_focus;
mod nav_menu;
mod nav_places;
mod nav_rules;
mod navigate;
mod not_found;
mod offline_mode;
mod offline_nav;
mod offline_notice;
mod offline_resync;
mod opening;
mod page_host;
mod page_layers;
pub mod platform;
#[cfg(target_os = "linux")]
mod power_hold;
mod profile_import;
mod queue_ring;
mod route_progress;
mod scrollbar;
mod secure;
mod settle;
mod skin_trace;
mod stage;
mod store;
mod title_bar;
mod transition;
mod update;
mod update_ui;
mod vault;
mod voyage;
mod witness;
#[cfg(target_os = "linux")]
mod x11_scale;

use gpui::{App, AppContext as _};
use tentacle_gpui_kit::{i18n, route, theme};

pub use launch::Launch;
// Ce que `--build-info` dit du paquet (build compilé, canal des mises à jour) : lu par le binaire.
pub use update::build_info_json;

/// Démarre le bureau : le moteur, les routes de la coquille, la fenêtre. À appeler APRÈS le kit et
/// les zones (elles ont posé leurs routes), l'environnement tokio étant entré (`launch::runtime()`).
pub fn start(launch: &Launch, cx: &mut App) {
    start_with(launch, cx, |_| {});
}

/// `start`, avec ce qui doit se décider APRÈS le moteur et la séance relue mais AVANT la fenêtre (L-7 :
/// l'adresse d'arrivée — le lancement en Octave — pour que la première image soit déjà la bonne page).
pub fn start_with(launch: &Launch, cx: &mut App, before_window: impl FnOnce(&mut App)) {
    let _ = std::fs::create_dir_all(&launch.data_dir);
    match journal::open(&launch.data_dir) {
        Some(path) => eprintln!("[bureau] journal : {}", path.display()),
        None => eprintln!("[bureau] journal : la sortie d'erreur seulement"),
    }
    log::info!(
        "bureau GPUI {} — profil {}",
        host::APP_VERSION,
        launch.data_dir.display()
    );
    tentacle_gpui_kit::runtime::set_handle(launch::runtime().handle().clone());
    calm::watch();
    engine_boot::start(launch, cx);
    tentacle_gpui_kit::launch_clock::mark("moteur démarré, séance relue");
    // Le mode hors ligne : la sonde du moteur, la bascule, les gardes, le message de passage.
    offline_mode::install(cx);
    // Les messages d'un tableau de bord d'administration (« Sessions en direct »), au-dessus de tout.
    admin_message::install(cx);
    avatar_offline::install(launch.data_dir.clone(), cx);
    // La veille en direct dès la séance ouverte : l'accueil suit ce qui change ailleurs (« Reprendre »).
    live_watch::install(cx);
    tentacle_gpui_kit::images::set_disk_cache(launch.data_dir.join("cache").join("images"));
    theme::extract::set_file(launch.data_dir.join("cache").join("film-skins.bin"));
    tentacle_gpui_kit::ribbon::set_dir(&launch.data_dir.join("cache"));
    tentacle_gpui_kit::ribbon::setting::install(cx);
    offline_resync::install(cx);
    apply_device_theme(cx);
    theme::choice::install(cx);
    column::install(cx);
    account_sign_out::install(cx);
    // Les animations se jouent-elles ? Le réglage de l'app, le système, la batterie.
    calm::follow(cx);
    #[cfg(target_os = "linux")]
    power_hold::install(launch.background || launch.bench_port.is_some(), cx);
    apply_bench_appearance(cx);

    witness::register(cx);
    gallery::register(cx);
    gallery_mue::register(cx);
    // Tant qu'aucune zone n'a posé l'accueil, le témoin en tient lieu.
    if !route::knows("/", cx) {
        route::register(cx, "/", |_, _, _, cx| {
            cx.new(|cx| witness::WitnessPage::new(None, cx)).into()
        });
    }
    // Les adresses d'avant (cloche, liens) mènent où la référence les mène (REC-39).
    route::legacy::install(cx);
    if let Some(address) = &launch.start_route {
        route::replace(address.as_str(), cx);
    }
    // Relancé par l'assistant de mise à jour : l'écran d'avant, dès la première image.
    let args: Vec<String> = std::env::args().collect();
    if let Some(address) = update::resume_route(&args) {
        route::replace(address, cx);
    }
    // Les gardes des zones dès la première image (sans session : la connexion, pas l'accueil).
    route::apply_guards(cx);

    menus::install(cx);
    // Le menu de débogage de la référence : l'app d'essai (`apps/desktop/run.sh`), ou un banc qui le
    // demande (`TENTACLE_DEBUG_MENU=1`) ; jamais un paquet livré.
    if debug::wanted() {
        debug::install(cx);
    }
    // L'ouverture : jamais sur un banc.
    opening::begin(!launch.background);
    glass::prepare_frame_source();
    before_window(cx);
    tentacle_gpui_kit::launch_clock::mark("avant la fenêtre");
    // Un banc vit derrière, souris factice : c'est lui qui dit s'il est devant.
    if launch.background {
        tentacle_gpui_kit::front::rehearse(cx);
    } else {
        covered::install(cx);
    }
    main_window::open(launch, cx);
    tentacle_gpui_kit::launch_clock::mark("fenêtre ouverte");
    if let Some(port) = launch.bench_port {
        tentacle_gpui_kit::bench::enable();
        bench::open(port, cx);
    }
    if !launch.background {
        cx.activate(true);
    }
    // La mise à jour : le moteur décide, le pilote constate et exécute (éteint sans flux compilé :
    // aucun réseau). À la sortie, une mise à jour prête se pose. L'écran (avis, obligatoire) suit.
    update_ui::install(cx);
    migration_screen::install(cx);
    if tentacle_gpui_kit::engine::is_installed(cx) {
        let (client, data_dir) = (tentacle_gpui_kit::engine::client(cx), launch.data_dir.clone());
        let rt = launch::runtime().handle().clone();
        cx.spawn(async move |cx| update::drive(cx.clone(), client, data_dir, rt, args).await)
            .detach();
    }
    cx.on_app_quit(|_| async { update::on_quit() }).detach();
    // La dernière fenêtre fermée : l'app s'en va (comme la coquille CEF).
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            exit::request(cx);
        }
    })
    .detach();
}

/// Le thème gardé sur l'appareil (`tentacle_theme_mode` : `light`, `dark`, `auto` — la clé et les
/// valeurs de la référence) ; jamais réglé : sombre. `auto` suit l'apparence du système au lancement.
fn apply_device_theme(cx: &mut App) {
    let system_is_dark = matches!(
        cx.window_appearance(),
        gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
    );
    let stored = tentacle_gpui_kit::device::get("tentacle_theme_mode", cx);
    theme::set_mode(theme_mode_of(stored.as_deref(), system_is_dark), cx);
}

/// PUR, testé : la valeur gardée → le schéma.
fn theme_mode_of(stored: Option<&str>, system_is_dark: bool) -> theme::ThemeMode {
    match stored {
        Some("light") => theme::ThemeMode::Light,
        Some("auto") if !system_is_dark => theme::ThemeMode::Light,
        _ => theme::ThemeMode::Dark,
    }
}

/// Banc : `TENTACLE_THEME=light|dark`, `TENTACLE_LANG=fr|en` (sinon : sombre, français — les
/// réglages de l'appareil se liront par le moteur avec la zone `comptes`).
fn apply_bench_appearance(cx: &mut App) {
    match std::env::var("TENTACLE_THEME").as_deref() {
        Ok("light") => theme::set_mode(theme::ThemeMode::Light, cx),
        Ok("dark") => theme::set_mode(theme::ThemeMode::Dark, cx),
        _ => {}
    }
    if let Ok(tag) = std::env::var("TENTACLE_LANG") {
        i18n::set_lang(i18n::Lang::from_tag(&tag), cx);
    }
}

#[cfg(test)]
mod tests {
    use super::theme_mode_of;
    use tentacle_gpui_kit::theme::ThemeMode;

    #[test]
    fn the_stored_theme_mode_decides_and_dark_is_the_default() {
        assert_eq!(theme_mode_of(None, false), ThemeMode::Dark);
        assert_eq!(theme_mode_of(Some("light"), true), ThemeMode::Light);
        assert_eq!(theme_mode_of(Some("dark"), false), ThemeMode::Dark);
        assert_eq!(theme_mode_of(Some("auto"), false), ThemeMode::Light);
        assert_eq!(theme_mode_of(Some("auto"), true), ThemeMode::Dark);
        assert_eq!(theme_mode_of(Some("abîmé"), false), ThemeMode::Dark);
    }
}
