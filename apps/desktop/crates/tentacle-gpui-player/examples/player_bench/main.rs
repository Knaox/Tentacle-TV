//! Le BANC du lecteur (jamais livré) : une fenêtre GPUI transparente, le lecteur dessous, un
//! habillage témoin dessus, et une épreuve écrite ligne à ligne sur la sortie standard.
//!
//! `TENTACLE_PLAYER_BENCH=<play|hdr|pip|pip-inpage|preview|preview-decoder|seeks|mem|mem-switch|exact>` choisit l'épreuve ; `TENTACLE_PLAYER_FILE` le média
//! (`preview` : `TENTACLE_PLAYER_MEDIA`, le dossier des médias de banc) ;
//! `TENTACLE_BENCH_BACKGROUND=1` range la fenêtre hors de l'écran à 8 points près (jamais devant) ;
//! `TENTACLE_BENCH_WINDOW=<largeur>x<hauteur>` : sa taille en points ;
//! sans épreuve : la fenêtre au premier plan, pour l'œil. Toujours MUET (`ao=null`).
mod exact;
mod gpu;
mod mem;
mod mem_switch;
mod pip;
#[cfg(target_os = "linux")]
mod pip_inpage;
mod play;
mod preview;
mod preview_decoder;
mod preview_stage;
mod report;
mod seeks;
mod stage;
mod stall;

use gpui::{
    App, AppContext, Bounds, WindowBackgroundAppearance, WindowBounds, WindowKind, WindowOptions, point, px, size,
};

// L'allocateur de l'app (mimalloc, comme le binaire livré) : la mémoire rendue se mesure avec lui.
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

unsafe extern "C" {
    fn mi_collect(force: bool);
}

fn reclaim_now() {
    // SAFETY : fonction de mimalloc, sûre depuis n'importe quel fil.
    unsafe { mi_collect(true) };
}

fn main() {
    // Une panique SORT (code 101) au lieu d'avorter : un avortement fait surgir le dialogue
    // « a quitté de manière imprévue » de macOS AU PREMIER PLAN.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("panique : {info}");
        std::process::exit(101);
    }));
    tentacle_gpui_player::hooks::allow_bench(true);
    tentacle_gpui_player::hooks::force_silent(true);
    tentacle_gpui_player::hooks::set_reclaim(reclaim_now);
    // Le cache de shaders de mpv, comme l'app le pose dans son profil (`TENTACLE_BENCH_CACHE_DIR`).
    if let Some(dir) = std::env::var_os("TENTACLE_BENCH_CACHE_DIR") {
        tentacle_gpui_player::hooks::set_cache_dir(std::path::Path::new(&dir));
    }
    // La purge périodique de l'app (toutes les 4 s, sur un fil à elle), comme le binaire livré.
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(4));
            // SAFETY : fonction de mimalloc, sûre depuis n'importe quel fil.
            unsafe { mi_collect(false) };
        }
    });
    tentacle_gpui_player::video::prepare_platform();
    // Les icônes du kit (le PiP, l'habillage) : les mêmes actifs que l'app.
    gpui_platform::application()
        .with_assets(tentacle_gpui_kit::Assets)
        .run(|cx: &mut App| {
            let background = std::env::var_os("TENTACLE_BENCH_BACKGROUND").is_some();
            tentacle_gpui_player::hooks::set_background(background);
            // `TENTACLE_BENCH_WINDOW=1920x1080` : la fenêtre du banc, en points (1 280 × 720 d'office) — les
            // sous-titres et la sortie de mpv se calculent à SA taille en pixels.
            let asked = std::env::var("TENTACLE_BENCH_WINDOW").ok().and_then(|text| {
                let (width, height) = text.split_once('x')?;
                Some((width.parse::<f32>().ok()?, height.parse::<f32>().ok()?))
            });
            let (width, height) = asked.unwrap_or((1280.0, 720.0));
            let window_size = size(px(width), px(height));
            let bounds = match cx.primary_display().filter(|_| background) {
                Some(display) => {
                    let screen = display.bounds();
                    // Le coin haut-gauche reste à l'écran : la couche vidéo y est présentée pour de vrai.
                    Bounds::new(
                        point(
                            screen.origin.x + screen.size.width - px(8.0),
                            screen.origin.y + screen.size.height - px(8.0),
                        ),
                        window_size,
                    )
                }
                None => Bounds::centered(None, window_size, cx),
            };
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                kind: if background {
                    WindowKind::PopUp
                } else {
                    WindowKind::Normal
                },
                focus: !background,
                // La page est transparente là où elle ne peint rien : la vidéo paraît dessous.
                window_background: WindowBackgroundAppearance::Transparent,
                ..Default::default()
            };
            let bench = std::env::var("TENTACLE_PLAYER_BENCH");
            if matches!(bench.as_deref(), Ok("preview" | "preview-decoder")) {
                // L'aperçu est PEINT par GPUI : une page opaque, comme l'accueil.
                let options = WindowOptions {
                    window_background: WindowBackgroundAppearance::Opaque,
                    ..options
                };
                let handle = cx
                    .open_window(options, |_, cx| cx.new(preview_stage::PreviewBench::new))
                    .expect("ouverture de la fenêtre");
                if bench.as_deref() == Ok("preview-decoder") {
                    return preview_decoder::start(handle, cx);
                }
                return preview::start(handle, cx);
            }
            let handle = cx
                .open_window(options, |window, cx| cx.new(|cx| stage::BenchStage::new(window, cx)))
                .expect("ouverture de la fenêtre");
            if !background {
                cx.activate(true);
            }
            match std::env::var("TENTACLE_PLAYER_BENCH").as_deref() {
                Ok("play") => play::start(handle, false, cx),
                Ok("hdr") => play::start(handle, true, cx),
                Ok("pip") => pip::start(handle, cx),
                #[cfg(target_os = "linux")]
                Ok("pip-inpage") => pip_inpage::start(handle, cx),
                Ok("seeks") => seeks::start(handle, cx),
                Ok("mem") => mem::start(handle, cx),
                Ok("mem-switch") => mem_switch::start(handle, cx),
                Ok("exact") => exact::start(handle, cx),
                Ok(other) => {
                    eprintln!("épreuve inconnue : {other}");
                    std::process::exit(2);
                }
                Err(_) => play::open_for_the_eye(handle, cx),
            }
        });
}
