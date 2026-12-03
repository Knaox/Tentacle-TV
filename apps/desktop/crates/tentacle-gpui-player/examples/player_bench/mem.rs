//! L'épreuve « mémoire » : ce qu'une lecture coûte en mémoire HÔTE et où est la vidéo — plusieurs
//! lectures ENCHAÎNÉES du même média (un fichier, ou un flux HTTP : la réserve réseau se remplit),
//! chacune relevée toutes les 5 s (mémoire du processus, réserve du démultiplexeur, décodeur),
//! puis arrêtée ; l'arrêt doit RENDRE la mémoire, lecture après lecture (pas d'escalier).
//!
//! `TENTACLE_PLAYER_FILE` : le média (chemin ou `http://…`) ; `TENTACLE_BENCH_PLAY_SECS` : la durée
//! d'une lecture (40) ; `TENTACLE_BENCH_ROUNDS` : le nombre de lectures (3) ;
//! `TENTACLE_BENCH_MAX_ADDED_MIB` : ce qu'une lecture a le droit d'AJOUTER à la mémoire
//! PROPORTIONNELLE du processus (250 ; 400 en logiciel, où les images décodées vivent en mémoire
//! centrale) — le PSS, la colonne « Mémoire » du Moniteur système de Plasma : tas, réserve,
//! mappings du pilote, et la part des bibliothèques que nul autre ne partage ;
//! `TENTACLE_BENCH_SOFTWARE=1` : le décodage logiciel est attendu (codec que la carte ne sait pas
//! lire, H.264 avec le pilote NVIDIA) — sinon le matériel est exigé, images restées sur la carte ;
//! `TENTACLE_BENCH_SEEK_BACK=<s>` : à la fin de chaque lecture, un retour en arrière de tant de
//! secondes (le saut exact des flèches), chronométré — dans la réserve arrière ou par le réseau ;
//! `TENTACLE_BENCH_SID=<n>` : la piste de sous-titres n° n est choisie dès la première image (ce
//! que pèsent le rendu des sous-titres et ses polices) ; `TENTACLE_BENCH_BITRATE=<bit/s>` : le
//! débit du flux, dit au lecteur comme le fait la séance (sa réserve arrière se compte en secondes).
use gpui::{App, AsyncApp, WindowHandle};
use tentacle_gpui_player::contract::{LoadRequest, PlayerNotice, SeekMode, StreamKind};

use crate::report::{Memory, Report, pause};
use crate::stage::BenchStage;

/// Après l'arrêt, la mémoire revient à ce qu'elle était après la PREMIÈRE lecture, à tant près.
const STAIRCASE_MIB: f64 = 30.0;

pub(crate) fn env_number(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn request() -> LoadRequest {
    let url = std::env::var("TENTACLE_PLAYER_FILE").expect("TENTACLE_PLAYER_FILE : le média de l'épreuve");
    let kind = if url.starts_with("http") {
        StreamKind::Progressive
    } else {
        StreamKind::Local
    };
    // Le débit du flux, comme la séance le dit au lecteur : la réserve arrière le suit.
    let bitrate = std::env::var("TENTACLE_BENCH_BITRATE")
        .ok()
        .and_then(|v| v.parse().ok());
    LoadRequest {
        url,
        kind,
        title: "Banc mémoire".into(),
        engine_options: tentacle_gpui_player::video::reserve_options(bitrate),
        ..Default::default()
    }
}

pub fn start(handle: WindowHandle<BenchStage>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut report = Report::default();
        pause(cx, 600).await;
        run(handle, cx, &mut report).await;
        report.finish();
    })
    .detach();
}

pub(crate) fn read<R>(
    handle: WindowHandle<BenchStage>,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut BenchStage, &mut gpui::Window, &mut gpui::Context<BenchStage>) -> R,
) -> R {
    handle.update(cx, f).expect("fenêtre fermée")
}

pub(crate) fn mpv(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, name: &'static str) -> String {
    read(handle, cx, |s, _, cx| s.player.read(cx).mpv_property(name)).unwrap_or_default()
}

fn json(text: &str) -> serde_json::Value {
    serde_json::from_str(text).unwrap_or(serde_json::Value::Null)
}

/// La réserve du démultiplexeur : (octets tenus, secondes d'avance).
pub(crate) fn reserve(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp) -> (f64, f64) {
    let state = json(&mpv(handle, cx, "demuxer-cache-state"));
    let mib = state["total-bytes"].as_f64().unwrap_or(0.0) / (1024.0 * 1024.0);
    (mib, state["cache-duration"].as_f64().unwrap_or(0.0))
}

/// Un retour en arrière de `back` secondes, comme les flèches du lecteur (saut exact) : le temps
/// jusqu'à l'image retrouvée, et ce que la réserve tenait derrière la position au départ.
async fn seek_back(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, back: f64) -> String {
    let position: f64 = mpv(handle, cx, "time-pos").parse().unwrap_or(0.0);
    let state = json(&mpv(handle, cx, "demuxer-cache-state"));
    let behind = state["seekable-ranges"][0]["start"]
        .as_f64()
        .map_or(0.0, |start| (position - start).max(0.0));
    read(handle, cx, |stage, _, cx| {
        stage.notices.clear();
        stage.loaded_at = Some(std::time::Instant::now());
        stage
            .player
            .update(cx, |p, _| p.seek((position - back).max(0.0), SeekMode::Exact));
    });
    let mut landed = None;
    for _ in 0..400 {
        pause(cx, 10).await;
        landed = read(handle, cx, |s, _, _| {
            s.notice_at(|n| matches!(n, PlayerNotice::SeekCompleted { .. }))
        });
        if landed.is_some() {
            break;
        }
    }
    let how = if behind >= back {
        "dans la réserve"
    } else {
        "par le réseau"
    };
    format!("{landed:.0?} ms, {how} (la réserve tenait {behind:.1} s derrière)")
}

/// La mémoire vidéo du processus, carte par carte — relevée hors du fil de l'interface.
async fn cards(cx: &mut AsyncApp) -> String {
    cx.background_executor().spawn(async { crate::gpu::usage() }).await
}

/// La page continue de se dessiner (comme celle de l'app) pendant `ms`.
pub(crate) async fn breathe(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, ms: u64) {
    for _ in 0..ms / 100 {
        read(handle, cx, |_, window, _| window.refresh());
        pause(cx, 100).await;
    }
}

async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report) {
    let seconds = env_number("TENTACLE_BENCH_PLAY_SECS", 40.0) as u64;
    let rounds = env_number("TENTACLE_BENCH_ROUNDS", 3.0) as usize;
    let software = std::env::var_os("TENTACLE_BENCH_SOFTWARE").is_some();
    let allowed = env_number("TENTACLE_BENCH_MAX_ADDED_MIB", if software { 400.0 } else { 250.0 });

    let specs = read(handle, cx, |_, window, _| window.gpu_specs());
    report.fact(
        "carte_de_gpui",
        specs.map_or("inconnue".to_owned(), |s| {
            format!("{} ({} {})", s.device_name, s.driver_name, s.driver_info)
        }),
    );
    breathe(handle, cx, 2000).await;
    let before = Memory::now();
    report.fact("memoire_avant", before);
    report.fact("carte_avant", cards(cx).await);

    let mut after_first: Option<Memory> = None;
    for round in 1..=rounds {
        read(handle, cx, |stage, _, cx| {
            stage.notices.clear();
            stage.loaded_at = Some(std::time::Instant::now());
            stage.player.update(cx, |p, cx| p.load(request(), cx));
        });
        let mut first = None;
        for _ in 0..400 {
            pause(cx, 50).await;
            first = read(handle, cx, |s, _, _| {
                s.notice_at(|n| matches!(n, PlayerNotice::FirstFrame { .. }))
            });
            let failed = read(handle, cx, |s, _, _| {
                s.notice_at(|n| matches!(n, PlayerNotice::Failed { .. }))
            });
            if first.is_some() || failed.is_some() {
                break;
            }
        }
        report.check(
            &format!("lecture {round} : première image"),
            first.is_some(),
            format!("{first:.0?} ms"),
        );
        if first.is_none() {
            break;
        }
        if let Ok(track) = std::env::var("TENTACLE_BENCH_SID") {
            read(handle, cx, |s, _, cx| s.player.read(cx).mpv_set("sid", &track));
        }

        // La lecture : un relevé toutes les 5 s — la mémoire monte-t-elle avec la réserve ?
        let mut peak = Memory::now();
        let mut held = (0.0_f64, 0.0_f64);
        for tick in 1..=seconds / 5 {
            breathe(handle, cx, 5000).await;
            let now = Memory::now();
            let (mib, ahead) = reserve(handle, cx);
            held = (held.0.max(mib), held.1.max(ahead));
            println!(
                "fait   lecture {round} t={:>3}s : {now} ; réserve {mib:.0} Mio / {ahead:.0} s ; position {} s",
                tick * 5,
                mpv(handle, cx, "time-pos").split('.').next().unwrap_or("?"),
            );
            if now.pss > peak.pss {
                peak = now;
            }
        }

        let back = env_number("TENTACLE_BENCH_SEEK_BACK", 0.0);
        if back > 0.0 {
            let landed = seek_back(handle, cx, back).await;
            report.fact(&format!("lecture {round} retour de {back:.0} s"), landed);
            breathe(handle, cx, 1500).await;
        }
        let params = json(&mpv(handle, cx, "video-params"));
        let hw = mpv(handle, cx, "hwdec-current");
        let pixel = params["pixelformat"].as_str().unwrap_or("?").to_owned();
        let inner = params["hw-pixelformat"].as_str().unwrap_or("-").to_owned();
        report.fact(
            &format!("lecture {round} video"),
            format!(
                "{} {}x{} ; hwdec-current {hw} ; images {pixel} ({inner}) ; sautées {} ; en retard {}",
                mpv(handle, cx, "video-codec"),
                params["w"],
                params["h"],
                mpv(handle, cx, "frame-drop-count"),
                mpv(handle, cx, "vo-delayed-frame-count"),
            ),
        );
        report.fact(&format!("lecture {round} carte"), cards(cx).await);
        if round == 1 {
            report.decoder(&hw);
            if !software {
                // Une image restée sur la carte se dit par son format MATÉRIEL (`vulkan`, `vaapi`,
                // `cuda`…) et n'a de format de pixels qu'« intérieur » ; une copie (`*-copy`) rend
                // des images en mémoire système (`nv12`, `p010`…).
                report.check(
                    "les images décodées restent sur la carte (aucune copie)",
                    inner != "-" && !hw.ends_with("-copy"),
                    format!("{pixel} ({inner})"),
                );
            }
        }
        let added = peak.pss - before.pss;
        report.check(
            &format!("lecture {round} : la mémoire ajoutée (PSS) reste sous {allowed:.0} Mio"),
            added <= allowed,
            format!(
                "+{added:.0} Mio (résidente +{:.0}, anonyme +{:.0} ; pic {peak}) ; réserve au plus {:.0} Mio / {:.0} s",
                peak.rss - before.rss,
                peak.anon - before.anon,
                held.0,
                held.1
            ),
        );

        // L'arrêt : cœur détruit hors du fil de l'interface, sa mémoire rendue au système.
        read(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
        breathe(handle, cx, 6000).await;
        let after = Memory::now();
        report.fact(&format!("lecture {round} arrêtée"), after);
        report.fact(&format!("lecture {round} arrêtée, carte"), cards(cx).await);
        match &after_first {
            None => {
                // Ce que la PREMIÈRE lecture laisse : les bibliothèques chargées une fois (libmpv,
                // FFmpeg, libplacebo), l'instance Vulkan gardée, les caches du pilote.
                report.fact(
                    "reste_de_la_premiere_lecture",
                    format!(
                        "résidente {:+.0} Mio, proportionnelle {:+.0}, anonyme {:+.0}, fichiers {:+.0}",
                        after.rss - before.rss,
                        after.pss - before.pss,
                        after.anon - before.anon,
                        after.file - before.file
                    ),
                );
                after_first = Some(after);
            }
            Some(reference) => {
                // L'anonyme (tas, réserve) : le nombre stable — les pages de fichiers vont et viennent
                // avec la pression mémoire de l'hôte.
                let drift = (after.anon + after.swap) - (reference.anon + reference.swap);
                report.check(
                    &format!("lecture {round} : l'arrêt rend la mémoire (pas d'escalier)"),
                    drift <= STAIRCASE_MIB,
                    format!(
                        "anonyme {drift:+.0} Mio contre l'arrêt de la lecture 1 (résidente {:+.0})",
                        after.rss - reference.rss
                    ),
                );
            }
        }
    }
    report.fact("memoire_apres", Memory::now());
}
