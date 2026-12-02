//! L'épreuve « lecture » : mpv sous la fenêtre GPUI — montage, première image, images affichées,
//! page transparente au-dessus, redimensionnement, sortie (mémoire rendue). `hdr` y ajoute le
//! verdict par le COUPLE source / sortie et l'état EDR de la couche.
use gpui::{App, AsyncApp, WindowHandle, px, size};
use tentacle_gpui_player::contract::{LoadRequest, PlayerNotice, StreamKind};
use tentacle_gpui_player::video::diagnose::hdr_verdict;
use tentacle_gpui_player::video::surface::layer_counters;

use crate::report::{Report, footprint_mib, pause, rss_mib};
use crate::stage::BenchStage;

fn request() -> LoadRequest {
    let url = std::env::var("TENTACLE_PLAYER_FILE").expect("TENTACLE_PLAYER_FILE : le média de l'épreuve");
    let kind = if url.starts_with("http") {
        StreamKind::Progressive
    } else {
        StreamKind::Local
    };
    LoadRequest {
        url,
        kind,
        title: "Banc".into(),
        ..Default::default()
    }
}

/// Pour l'œil : la fenêtre au premier plan, le média joué (muet), rien d'autre.
pub fn open_for_the_eye(handle: WindowHandle<BenchStage>, cx: &mut App) {
    if std::env::var_os("TENTACLE_PLAYER_FILE").is_none() {
        return;
    }
    let _ = handle.update(cx, |stage, _, cx| {
        stage.loaded_at = Some(std::time::Instant::now());
        stage.player.update(cx, |p, cx| p.load(request(), cx));
    });
}

pub fn start(handle: WindowHandle<BenchStage>, hdr: bool, cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut report = Report::default();
        pause(cx, 600).await;
        run(handle, hdr, cx, &mut report).await;
        report.finish();
    })
    .detach();
}

fn read<R>(
    handle: WindowHandle<BenchStage>,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut BenchStage, &mut gpui::Window, &mut gpui::Context<BenchStage>) -> R,
) -> R {
    handle.update(cx, f).expect("fenêtre fermée")
}

fn mpv(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, name: &'static str) -> String {
    read(handle, cx, |s, _, cx| s.player.read(cx).mpv_property(name)).unwrap_or_default()
}

async fn run(handle: WindowHandle<BenchStage>, hdr: bool, cx: &mut AsyncApp, report: &mut Report) {
    let before = (rss_mib(), footprint_mib());
    report.fact(
        "memoire_avant_mib",
        format!("rss {:.0} empreinte {:?}", before.0, before.1),
    );

    // Le gel du fil de l'interface : au repos, puis de l'ouverture à 3 s après la première image.
    let stalls = crate::stall::start(handle, cx);
    pause(cx, 1000).await;
    let idle = crate::stall::take_worst_ms(&stalls);
    // `load` fait naître le cœur et la surface SUR le fil de l'interface : ce qu'il y coûte.
    let load_ms = read(handle, cx, |stage, _, cx| {
        stage.loaded_at = Some(std::time::Instant::now());
        stage.player.update(cx, |p, cx| p.load(request(), cx));
        stage.loaded_at.map_or(0.0, |at| at.elapsed().as_secs_f64() * 1000.0)
    });
    // La première image : l'avis du lecteur (mpv `playback-restart`).
    let mut first = None;
    for _ in 0..200 {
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
    let loaded = read(handle, cx, |s, _, _| {
        s.notice_at(|n| matches!(n, PlayerNotice::Loaded { .. }))
    });
    report.check(
        "première image annoncée par le lecteur",
        first.is_some(),
        format!("fichier ouvert à {loaded:.0?} ms, première image à {first:.0?} ms après load"),
    );
    pause(cx, 3000).await;
    let opening = crate::stall::take_worst_ms(&stalls);
    report.fact(
        "gel_ui_ms",
        format!("repos {idle:.0} ; ouverture {opening:.0} (dont load sur le fil {load_ms:.0})"),
    );

    let diag = read(handle, cx, |s, _, cx| s.player.read(cx).diagnostics());
    report.fact("diagnostic", &diag);
    let params = mpv(handle, cx, "video-params");
    let target = mpv(handle, cx, "video-target-params");
    report.fact("video-params", &params);
    report.fact("video-target-params", &target);
    report.fact("hwdec-current", mpv(handle, cx, "hwdec-current"));
    report.fact("video-codec", mpv(handle, cx, "video-codec"));
    report.fact(
        "current-vo / gpu-context",
        format!(
            "{} / {}",
            mpv(handle, cx, "current-vo"),
            mpv(handle, cx, "current-gpu-context")
        ),
    );
    let decoded: f64 = mpv(handle, cx, "estimated-frame-number").parse().unwrap_or(0.0);
    let dropped = mpv(handle, cx, "frame-drop-count");
    let delayed = mpv(handle, cx, "vo-delayed-frame-count");
    report.check(
        "des images sont décodées et la position avance",
        decoded > 30.0,
        format!("image n° {decoded}, sautées {dropped}, en retard {delayed}"),
    );
    let hw = mpv(handle, cx, "hwdec-current");
    // macOS : VideoToolbox ; ailleurs, le décodeur du GPU (Linux : nvdec, vaapi…) — jamais « no ».
    report.check(
        "décodage matériel (jamais le logiciel en silence)",
        if cfg!(target_os = "macos") {
            hw.contains("videotoolbox")
        } else {
            !hw.is_empty() && hw != "no"
        },
        &hw,
    );

    // Compteurs de la couche et ordre des vues : relevés par macOS seulement (ailleurs, la chaîne de
    // mpv présente elle-même) — de simples constats.
    let counters = layer_counters();
    report.fact("couche", format!("{counters:?}"));
    let stacking = read(handle, cx, |s, _, cx| s.player.read(cx).stacking());
    if cfg!(target_os = "macos") {
        report.check(
            "la couche a présenté des images à l'écran",
            counters.presented > 30,
            format!(
                "affichées {} / non affichées {} ; 1re demandée {:.0} ms, 1re affichée {:.0} ms",
                counters.presented, counters.not_presented, counters.first_acquire_ms, counters.first_present_ms
            ),
        );
        report.check(
            "la vue vidéo est rangée SOUS la vue de GPUI",
            stacking.starts_with("NSView <") && stacking.ends_with("GPUIView"),
            &stacking,
        );
    }
    let window_state = read(handle, cx, |s, _, cx| s.player.read(cx).window_state());
    report.fact("fenetre", &window_state);
    if let Some(path) = crate::report::shot(&window_state, if hdr { "hdr" } else { "play" }) {
        report.fact("capture", path);
    }

    // La page de GPUI au-dessus : transparente au centre (la vidéo paraît), peinte sur le bandeau.
    // Le rendu hors écran n'existe pas partout (Linux) : un constat, pas une panique.
    match read(handle, cx, |_, window, _| window.render_to_image()) {
        Ok(image) => {
            let (w, h) = (image.width(), image.height());
            let center = image.get_pixel(w / 2, h / 2).0;
            let bar = image.get_pixel(w / 2, h - (52.0 * w as f32 / 1280.0) as u32).0;
            report.check(
                "la page ne peint rien au centre (alpha 0)",
                center[3] == 0,
                format!("{center:?}"),
            );
            report.check(
                "le bandeau témoin est peint par-dessus la vidéo",
                bar[3] > 150,
                format!("{bar:?}"),
            );
        }
        Err(error) => report.fact("rendu hors écran", format!("indisponible : {error}")),
    }

    // La place suit la fenêtre : la couche prend le nouveau cadre, mpv la nouvelle taille.
    let frame_of = |diag: &serde_json::Value| diag["frame"].clone();
    report.check(
        "la couche remplit la fenêtre (1280 × 720)",
        frame_of(&diag) == serde_json::json!([0.0, 0.0, 1280.0, 720.0]),
        frame_of(&diag),
    );
    read(handle, cx, |_, window, _| window.resize(size(px(960.0), px(540.0))));
    pause(cx, 800).await;
    let diag = read(handle, cx, |s, _, cx| s.player.read(cx).diagnostics());
    report.check(
        "après redimensionnement, la couche suit (960 × 540)",
        frame_of(&diag) == serde_json::json!([0.0, 0.0, 960.0, 540.0]),
        format!("{} px {}", frame_of(&diag), diag["pixels"]),
    );
    let osd = mpv(handle, cx, "osd-dimensions/w");
    report.check(
        "mpv rend à la nouvelle taille",
        osd.parse::<f64>().unwrap_or(0.0) == diag["pixels"][0].as_f64().unwrap_or(-1.0),
        format!("osd-dimensions/w {osd}"),
    );

    if hdr {
        let gamma = |json: &str| {
            serde_json::from_str::<serde_json::Value>(json)
                .ok()
                .and_then(|v| v["gamma"].as_str().map(str::to_owned))
        };
        let (source, sink) = (gamma(&params), gamma(&target));
        let verdict = hdr_verdict(source.as_deref(), sink.as_deref());
        report.check(
            "verdict HDR par le COUPLE source / sortie : réel",
            verdict.code() == "real",
            format!("source {source:?} sortie {sink:?} → {}", verdict.code()),
        );
        // La couche Metal et l'EDR : macOS seulement. Ailleurs (Linux : la chaîne Vulkan de mpv,
        // décrite au compositeur par la WSI), le verdict ci-dessus fait foi, avec les primaires.
        if cfg!(target_os = "macos") {
            let layer = &diag["layer"];
            report.check(
                "la couche est en PQ, en EDR",
                layer["colorspace"]
                    .as_str()
                    .is_some_and(|c| c.contains("PQ") || c.contains("2100"))
                    && layer["edr"] == true,
                layer,
            );
            report.fact("marge_edr_ecran (maintenant, potentiel)", &diag["edr"]);
        } else {
            let primaries = serde_json::from_str::<serde_json::Value>(&target)
                .ok()
                .and_then(|v| v["primaries"].as_str().map(str::to_owned));
            report.check(
                "la sortie est en BT.2020",
                primaries.as_deref() == Some("bt.2020"),
                format!("{primaries:?}"),
            );
        }
    }

    // Un second fichier dans le lecteur CHAUD (l'épisode suivant) : la première image, sans l'init.
    read(handle, cx, |stage, _, cx| {
        stage.notices.clear();
        stage.loaded_at = Some(std::time::Instant::now());
        stage.player.update(cx, |p, cx| p.load(request(), cx));
    });
    let mut warm = None;
    for _ in 0..200 {
        pause(cx, 25).await;
        warm = read(handle, cx, |s, _, _| {
            s.notice_at(|n| matches!(n, PlayerNotice::FirstFrame { .. }))
        });
        if warm.is_some() {
            break;
        }
    }
    report.check(
        "lecteur chaud : première image du fichier suivant",
        warm.is_some_and(|ms| ms < 600.0),
        format!(
            "{warm:.0?} ms ; couche : 1re affichée {:.0} ms",
            layer_counters().first_present_ms
        ),
    );
    pause(cx, 500).await;

    // La sortie : cœur détruit, couche rendue, mémoire rendue.
    let playing = (rss_mib(), footprint_mib());
    read(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
    pause(cx, 2500).await;
    let after = (rss_mib(), footprint_mib());
    report.fact(
        "memoire_mib",
        format!(
            "avant rss {:.0} / empreinte {:?} ; en lecture {:.0} / {:?} ; après {:.0} / {:?}",
            before.0, before.1, playing.0, playing.1, after.0, after.1
        ),
    );
    let stacking = read(handle, cx, |s, _, cx| s.player.read(cx).stacking());
    report.check(
        "après l'arrêt, la vue vidéo a quitté la fenêtre",
        !stacking.contains("NSView <"),
        &stacking,
    );
    // La page continue de se dessiner après l'arrêt, comme celle de l'app (vécu sous Linux,
    // NVIDIA : la destruction de la sortie de mpv faisait planter le rendu de GPUI à l'image suivante).
    for _ in 0..40 {
        read(handle, cx, |_, window, _| window.refresh());
        pause(cx, 50).await;
    }
    report.check("la page se redessine encore après l'arrêt", true, "40 images");

    // Un cœur NEUF après l'arrêt (l'app en crée un à chaque lecture) : sous Linux, sa sortie reprend
    // l'instance Vulkan partagée (correctif mpv 0005) ; puis un second arrêt, la page toujours vivante.
    read(handle, cx, |stage, _, cx| {
        stage.notices.clear();
        stage.loaded_at = Some(std::time::Instant::now());
        stage.player.update(cx, |p, cx| p.load(request(), cx));
    });
    let mut again = None;
    for _ in 0..200 {
        pause(cx, 50).await;
        again = read(handle, cx, |s, _, _| {
            s.notice_at(|n| matches!(n, PlayerNotice::FirstFrame { .. }))
        });
        if again.is_some() {
            break;
        }
    }
    report.check(
        "un cœur neuf après l'arrêt : première image",
        again.is_some(),
        format!("{again:.0?} ms"),
    );
    read(handle, cx, |s, _, cx| s.player.update(cx, |p, cx| p.stop(cx)));
    for _ in 0..40 {
        read(handle, cx, |_, window, _| window.refresh());
        pause(cx, 50).await;
    }
    report.check("la page se redessine après le second arrêt", true, "40 images");
}
