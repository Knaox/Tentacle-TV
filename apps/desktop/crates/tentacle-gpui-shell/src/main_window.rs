//! LA FENÊTRE de l'app : sa taille, ses feux, sa place ; et le coin où se range celle d'un banc.
use gpui::{
    App, AppContext, Bounds, TitlebarOptions, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions,
    point, px, size,
};
use tentacle_gpui_kit::route;

#[cfg(windows)]
use crate::background_windows;
use crate::launch::Launch;
use crate::{app, exit, glass, page_layers, platform};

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

/// Banc : `TENTACLE_BENCH_RATE=full` — la fenêtre d'arrière-plan à la cadence de l'écran, comme celle de
/// l'utilisateur au premier plan.
fn bench_full_rate() -> bool {
    cfg!(feature = "bench") && std::env::var("TENTACLE_BENCH_RATE").as_deref() == Ok("full")
}

/// Une fenêtre visible mais pas active (la main est dans une autre) se dessine-t-elle à la cadence de l'écran ? GPUI
/// la bride à 30 images par seconde, pour l'économie. Sous Linux elle reste entière sous les yeux, souvent sur le second
/// écran, et la molette la fait défiler sans la rendre active : bridée, elle saccade. Cachée, le compositeur ne lui
/// demande plus d'image : rien n'est perdu. PUR, testé.
fn full_rate_in_background(os: &str) -> bool {
    os == "linux"
}

/// La fenêtre de l'app : 1440 × 900 (celle du banc CEF), bande de titre transparente, feux de macOS dans
/// la colonne (`page_layers::lights_at`).
pub(crate) fn open(launch: &Launch, cx: &mut App) {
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
        // Une fenêtre qui n'est pas active ne se dessine qu'à 30 images par seconde (sauf sous Linux) ; un banc qui
        // filme l'ouverture ou mesure la fluidité, qui ne l'est jamais, garde la cadence de l'écran.
        inactive_frame_interval: WindowOptions::default()
            .inactive_frame_interval
            .filter(|_| !full_rate_in_background(std::env::consts::OS))
            .filter(|_| !crate::opening::on_a_bench() && !launch.full_rate && !bench_full_rate()),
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
            traffic_light_position: Some(page_layers::lights_at(route::chrome(cx))),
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
    use super::{background_corner, full_rate_in_background};

    #[test]
    fn a_window_in_view_never_stutters_under_linux() {
        assert!(full_rate_in_background("linux"));
        assert!(!full_rate_in_background("macos") && !full_rate_in_background("windows"));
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
