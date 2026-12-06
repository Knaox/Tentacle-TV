//! La COQUILLE du bureau GPUI : elle démarre le moteur, ouvre la fenêtre (bandeau des feux, barre
//! du haut, hôte de page, transitions) et suit les routes que les zones ont posées dans le kit.
//!
//! Une zone ne dépend JAMAIS de cette crate : ce qu'une page emploie de la coquille (le défilement
//! de page) lui arrive par le kit ou par ce que la coquille range autour d'elle.
//!
//! Session `socle` (vague 4).

mod account_face;
mod account_menu;
mod account_menu_rows;
mod account_sign_out;
mod admin_message;
mod app;
mod avatar_offline;
#[cfg(windows)]
mod background_windows;
mod bar_editor;
mod bar_editor_rows;
mod bench;
mod debug;
mod engine_boot;
mod exit;
mod gallery;
mod gallery_controls;
mod glass;
mod host;
pub mod journal;
pub mod launch;
mod live_watch;
mod marker;
pub mod menus;
mod migration_screen;
mod more_actions;
mod more_pages;
mod more_panel;
mod more_rules;
mod nav_clock;
mod nav_focus;
mod nav_menu;
mod nav_overflow;
mod nav_places;
mod nav_tabs;
mod navigate;
mod not_found;
mod octave_switch;
mod offline_mode;
mod offline_nav;
mod offline_notice;
mod offline_resync;
mod page_host;
mod parts;
pub mod platform;
mod profile_import;
mod queue_ring;
mod route_progress;
mod scrollbar;
mod secure;
mod store;
mod top_nav;
mod transition;
mod update;
mod update_ui;
mod vault;
mod witness;
#[cfg(target_os = "linux")]
mod x11_scale;

use gpui::{
    App, AppContext, Bounds, TitlebarOptions, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions,
    point, px, size,
};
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
    offline_resync::install(cx);
    apply_device_theme(cx);
    platform::follow_reduce_motion(cx);
    apply_bench_appearance(cx);

    witness::register(cx);
    gallery::register(cx);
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
    glass::prepare_frame_source();
    before_window(cx);
    tentacle_gpui_kit::launch_clock::mark("avant la fenêtre");
    open_main_window(launch, cx);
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

/// Le coin d'un banc en arrière-plan : ce qui reste à l'écran de sa fenêtre (largeur, hauteur, en
/// points), d'après son port — une plage par session, plusieurs lancements par plage. Les coins
/// forment une « antichaîne » (quand l'un s'élargit, il s'abaisse) : chacun garde un bout visible
/// quel que soit l'ordre des fenêtres. PUR, testé.
fn background_corner(port: Option<u16>) -> (f32, f32) {
    const STEP: f32 = 3.0;
    const SLOTS: u16 = 30;
    // La session (dizaine du port) puis le lancement (unité, trois au plus par session).
    let slot = port.map_or(0, |port| ((port / 10) % 10) * 3 + (port % 10).min(2));
    (8.0 + STEP * f32::from(slot), 8.0 + STEP * f32::from(SLOTS - 1 - slot))
}

/// La fenêtre de l'app : 1440 × 900 (celle du banc CEF), bande de titre transparente, feux de la
/// coquille CEF (groupe en 16, 13 dans le bandeau de 38).
fn open_main_window(launch: &Launch, cx: &mut App) {
    let window_size = size(px(launch.window_size.0), px(launch.window_size.1));
    // Arrière-plan : GPUI ne dessine plus une fenêtre ENTIÈREMENT recouverte — un panneau poussé
    // hors de l'écran, dont seul un coin reste visible pour macOS. Plusieurs bancs tournent à la
    // fois (un par session) : au même coin, celui du dessus RECOUVRAIT les autres, qui ne
    // dessinaient plus (`shot` blanc, relevé de `fiche`). Chaque port a donc SON coin — l'un plus
    // large et moins haut, l'autre plus étroit et plus haut : aucun ne contient l'autre.
    // Windows : la fenêtre de banc naît cachée et se gare elle-même (`background_windows`) — les
    // bornes « en coin » y seraient remplacées par le milieu de l'écran, au premier plan.
    let corner = launch.background && !launch.behind && !cfg!(windows);
    let bounds = match cx.primary_display().filter(|_| corner) {
        Some(display) => {
            let screen = display.bounds();
            let (across, down) = background_corner(launch.bench_port);
            Bounds::new(
                point(
                    screen.origin.x + screen.size.width - px(across),
                    screen.origin.y + screen.size.height - px(down),
                ),
                window_size,
            )
        }
        None => Bounds::centered(None, window_size, cx),
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        // Windows : un `PopUp` y est `WS_EX_TOPMOST` — la fenêtre normale, cachée jusqu'à être garée.
        show: !(cfg!(windows) && launch.background),
        kind: if launch.background && !cfg!(windows) {
            WindowKind::PopUp
        } else {
            WindowKind::Normal
        },
        focus: !launch.background,
        window_min_size: Some(size(px(960.0), px(600.0))),
        // La couche de GPUI n'est pas opaque : la vidéo vit dans une vue SOUS elle et ne paraît que
        // là où rien n'est peint (`Chrome::Stage`). Le lecteur remet la NSWindow opaque lui-même
        // (sinon macOS recalcule l'ombre de la fenêtre à chaque image) : ne jamais rappeler
        // `set_background_appearance` ensuite.
        window_background: WindowBackgroundAppearance::Transparent,
        titlebar: Some(TitlebarOptions {
            title: Some("Tentacle TV".into()),
            // macOS : la barre de titre se fond dans la page, feux tricolores posés dessus.
            // Windows et Linux : la barre de titre DU SYSTÈME, comme la coquille CEF (fenêtre SDL
            // décorée) — GPUI n'y dessine aucun bouton réduire / agrandir / fermer à notre place.
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(16.0), px(13.0))),
        }),
        app_id: Some("tentacle-tv".into()), // Linux : relie la fenêtre à son `.desktop` (celui de CEF).
        icon: platform::window_icon(),      // X11 : `_NET_WM_ICON` (les gestionnaires sans `.desktop`).
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    let behind = launch.behind;
    #[cfg(windows)]
    let park = launch.background.then_some(launch.bench_port);
    let opened = cx.open_window(options, move |window, cx| {
        // Banc du verre : à l'écran, derrière toutes les autres fenêtres.
        #[cfg(target_os = "macos")]
        if behind && let Some(view) = glass::native::view_of(window) {
            glass::native::send_behind(&view);
        }
        // Le verre natif (macOS 26) : l'hôte de cette fenêtre, et la porte du kit selon le réglage.
        glass::install(window, cx);
        exit::guard_main_window(window, cx);
        let root = cx.new(|cx| app::ShellRoot::new(window, cx));
        cx.new(|cx| gpui_base::Root::new(root, window, cx))
    });
    // Windows : posée APRÈS sa construction, et hors de toute mise à jour de la fenêtre — sinon son
    // `WM_SIZE` se perd (taille aberrante, aucun dessin : mesuré le 18/11).
    #[cfg(windows)]
    if let (Some(port), Ok(handle)) = (park, &opened) {
        let size = (f32::from(window_size.width), f32::from(window_size.height));
        let hwnd = handle
            .update(cx, |_, window, _| background_windows::hwnd_of(window))
            .ok()
            .flatten();
        background_windows::park(hwnd, port, size);
    }
    if let Err(error) = opened {
        log::error!("[coquille] fenêtre impossible : {error:#}");
    }
}

#[cfg(test)]
mod tests {
    use super::{background_corner, theme_mode_of};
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

    #[test]
    fn two_benches_never_hide_each_other() {
        let ports = [5710, 5711, 5712, 5720, 5730, 5731, 5740, 5750, 5780, 5799];
        for a in ports {
            for b in ports {
                let ((wa, ha), (wb, hb)) = (background_corner(Some(a)), background_corner(Some(b)));
                if (wa, ha) != (wb, hb) {
                    // Aucun coin ne contient l'autre : chacun garde un bout à lui.
                    assert!(!(wa >= wb && ha >= hb), "{a} couvrirait {b}");
                }
            }
        }
        assert_eq!(background_corner(None), background_corner(Some(5700)));
    }
}
