//! Le bureau GPUI de Tentacle TV — l'assemblage : le kit, le lecteur, chaque zone, puis la coquille.

// Windows, paquet livré (compilé sans `debug_assertions`) : une application FENÊTRÉE, pas une
// application console — sans quoi le menu Démarrer ouvre une console noire à côté de l'app (vu le
// 06/12 par les axes win-maj et win-profil). Les compilations de débogage gardent leur console pour
// les essais. `--build-info` se lit toujours par un tube (`packaging/build-info.sh`) : un processus
// fenêtré hérite des sorties qu'on lui passe.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod allocator;
mod big_alloc;
mod code_pages;
mod code_watch;
#[cfg(all(feature = "bench", target_os = "linux"))]
mod heap_pages;
#[cfg(all(feature = "bench", target_os = "linux"))]
mod heap_trace;
mod octave_launch;
mod settings_slots;
mod system_heap;

use tentacle_gpui_shell::{Launch, launch};

fn main() {
    // macOS : le tas du système en mode économe — libmalloc le lit avant `main`, le processus se relance
    // donc une fois, tout de suite (`system_heap.rs`, M-10).
    system_heap::relaunch_space_efficient();
    // L'horloge du lancement part avec le processus (L-7 : les jalons du démarrage, au journal).
    tentacle_gpui_kit::launch_clock::begin();
    // Un banc demande qui tient le tas (`heap_trace.rs`).
    #[cfg(all(feature = "bench", target_os = "linux"))]
    heap_trace::start();
    // Ce que ce binaire porte (la connexion directe à Jellyfin, H-11 ; son numéro de build et le
    // canal de ses mises à jour), pour les paquets et le pré-vol de la livraison : écrit, puis
    // rien d'autre — ni fenêtre, ni moteur.
    if std::env::args().nth(1).as_deref() == Some("--build-info") {
        let accounts = tentacle_gpui_accounts::build_info_json();
        println!("{}", tentacle_gpui_shell::build_info_json(&accounts));
        return;
    }
    // Une panique SORT (code 101) au lieu d'avorter : un avortement fait surgir le dialogue
    // « a quitté de manière imprévue » de macOS AU PREMIER PLAN, devant l'utilisateur.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("panique : {info}");
        std::process::exit(101);
    }));

    // Avant tout autre fil : le groupe de fils des lectures et décodages d'images est borné.
    allocator::bound_blocking_threads();
    // Avant tout autre fil : ce que le processus règle dans son environnement (pilote Vulkan du paquet).
    tentacle_gpui_shell::platform::prepare_process();

    let options = Launch::from_env();
    tentacle_gpui_kit::launch_clock::mark("profil résolu");
    // Les images du premier écran se lisent pendant que l'app s'installe.
    tentacle_gpui_kit::images::read_ahead(options.data_dir.join("cache").join("images"));
    // Le lecteur : ses variables de banc (`TENTACLE_LIBMPV`, `TENTACLE_MUTE`, `TENTACLE_VIDEO_TRACE`) ne
    // se lisent que dans un banc — jamais dans un lancement ordinaire ; en arrière-plan, aucune de
    // ses fenêtres (le PiP) ne passe devant.
    tentacle_gpui_player::hooks::allow_bench(options.bench_port.is_some());
    tentacle_gpui_player::hooks::set_background(options.background);
    // La mémoire : mimalloc rend au système ce qu'il libère (purge périodique), et TOUT DE SUITE à
    // la fin d'une lecture (le cache de mpv vient de partir) ou après une éviction d'images.
    allocator::start_reclaimer();
    tentacle_gpui_player::hooks::set_reclaim(allocator::player_core_gone);
    // Les shaders compilés de mpv restent dans le cache du profil, d'une lecture à l'autre.
    tentacle_gpui_player::hooks::set_cache_dir(&options.data_dir.join("cache"));
    tentacle_gpui_kit::runtime::set_reclaim(allocator::reclaim_now);
    // L'environnement tokio du moteur, ENTRÉ sur le fil de l'interface pour la vie de l'app.
    let _entered = launch::runtime().enter();

    gpui_platform::application()
        .with_assets(tentacle_gpui_kit::Assets)
        .run(move |cx: &mut gpui::App| {
            tentacle_gpui_kit::launch_clock::mark("application prête");
            // Les fils de travail de GPUI rendent leurs pages libres, comme le fil de purge.
            allocator::watch_workers(cx.background_executor().clone());
            gpui_base::init(cx);
            tentacle_gpui_kit::init(cx);
            tentacle_gpui_kit::launch_clock::mark("kit prêt");
            tentacle_gpui_player::init(cx);
            // Les lignes de Réglages que fournit le lecteur (« Décodage matériel »).
            settings_slots::install(cx);
            tentacle_gpui_browse::init(cx);
            tentacle_gpui_detail::init(cx);
            tentacle_gpui_accounts::init(cx);
            tentacle_gpui_admin::init(cx);
            tentacle_gpui_social::init(cx);
            tentacle_gpui_extensions::init(cx);
            tentacle_gpui_octave::init(cx);
            tentacle_gpui_kit::launch_clock::mark("zones prêtes");
            // Le hors ligne des films (`fiche`) : le pilote de transfert, sur le dossier de l'appareil.
            tentacle_gpui_offline::init(cx, options.data_dir.clone());
            // Son disque, lisible de toute zone (Octave : « X libres », « refusé faute de place »).
            tentacle_gpui_kit::device::set_free_space(tentacle_gpui_offline::driver::disk::free_bytes);
            // La coquille en dernier : elle démarre le moteur et ouvre la fenêtre sur les routes posées.
            // « Au démarrage, ouvrir » : Octave ou Tentacle (une adresse d'ouverture imposée l'emporte), décidé
            // AVANT la fenêtre — d'un trait sur le miroir du moteur, la première image est déjà Octave (L-7).
            let imposed = options.start_route.is_some();
            tentacle_gpui_shell::start_with(&options, cx, |cx| {
                octave_launch::install(imposed, cx);
                tentacle_gpui_octave::before_window(cx);
            });
            // L'icône de la marque dans le Dock, même pour un binaire lancé hors de son paquet (F-10).
            tentacle_gpui_shell::platform::set_app_icon(options.background);
        });
    // Linux : la boucle a rendu la main (fermeture PROPRE : `update::on_quit` a déjà posé une copie
    // prête). Le processus sort SANS les destructeurs des bibliothèques : ceux du pilote NVIDIA
    // démontent le GPU pendant qu'un fil de mpv s'en sert encore (une lecture, le PiP) — vidage
    // mémoire à chaque fermeture (vécu le 02/12/2026, pilote 620). Rien de Rust n'en dépend : les
    // statiques ne sont jamais détruites à la sortie ; les sorties standard sont vidées d'abord.
    #[cfg(target_os = "linux")]
    {
        use std::io::Write as _;
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().flush();
        // SAFETY : `_exit` termine le processus sur-le-champ, sans rien rendre.
        unsafe { libc::_exit(0) }
    }
}
