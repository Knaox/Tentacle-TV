//! L'épreuve « sauts » (I-1) : les sauts des flèches du lecteur (−10 s / +30 s, `absolute+exact` depuis
//! la position publiée, comme `skip_by`), seuls ou en RAFALES empilées, sur un long média — puis,
//! après chaque saut, l'écart image / son relevé par mpv (`avsync`), les images perdues et retardées.
//! La trace détaillée : `TENTACLE_VIDEO_TRACE` (et `TENTACLE_VIDEO_TRACE_MS=100`).
//!
//! `TENTACLE_PLAYER_SEEKS=<n>` : le nombre de gestes (40). `TENTACLE_PLAYER_SEEKS_INJECT=1` : juste après
//! la reprise de chaque saut, le décodage est mis À LA TRAÎNE 1 s (un filtre lourd) — l'image prend
//! du retard sur le son, l'état qui fait courir mpv — et l'on mesure combien de temps l'écart reste visible : avec
//! la garde d'après-saut (`video/mpv/seek_guard.rs`) contre sans (`TENTACLE_BENCH_NO_SEEK_GUARD=1`). Un saut « court » (vidéo en accéléré pour
//! rattraper le son) se voit à un |avsync| qui dépasse 100 ms une fois la lecture repartie.
use gpui::{AsyncApp, WindowHandle};
use tentacle_gpui_player::contract::{LoadRequest, SeekMode, StreamKind};

use crate::report::{Report, pause};
use crate::stage::BenchStage;

/// Au-delà, la vidéo court après le son (ou l'inverse) : visible à l'œil.
const VISIBLE_AV_S: f64 = 0.1;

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
        title: "Banc des sauts".into(),
        ..Default::default()
    }
}

fn prop(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, name: &str) -> Option<f64> {
    handle
        .update(cx, |s, _, cx| s.player.read(cx).mpv_property(name))
        .ok()
        .flatten()
        .and_then(|text| text.parse().ok())
}

fn prop_text(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, name: &str) -> Option<String> {
    handle
        .update(cx, |s, _, cx| s.player.read(cx).mpv_property(name))
        .ok()
        .flatten()
}

fn command(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, args: &[&str]) {
    let _ = handle.update(cx, |s, _, cx| s.player.read(cx).mpv_command(args));
}

/// Le saut des flèches : depuis la position PUBLIÉE du lecteur (celle que lit `skip_by`).
fn skip(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, delta: f64) {
    let _ = handle.update(cx, |s, _, cx| {
        s.player.update(cx, |player, _| {
            let state = player.state();
            let Some(position) = player.seek_target().or(state.position_seconds) else {
                return;
            };
            let mut target = (position + delta).max(0.0);
            // Près de la fin, on repart du début : l'épreuve ne bute jamais au bout du média.
            if let Some(duration) = state.duration_seconds.filter(|d| *d > 60.0)
                && target > duration - 40.0
            {
                target = 20.0;
            }
            player.seek(target, SeekMode::Exact);
        });
    });
}

/// Un petit générateur déterministe (pas de dépendance de plus pour un banc).
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        self.0 >> 33
    }
    fn delta(&mut self) -> f64 {
        if self.next().is_multiple_of(3) { -10.0 } else { 30.0 }
    }
}

pub fn start(handle: WindowHandle<BenchStage>, cx: &mut gpui::App) {
    cx.spawn(async move |cx| {
        let mut report = Report::default();
        pause(cx, 600).await;
        run(handle, cx, &mut report).await;
        report.finish();
    })
    .detach();
}

async fn run(handle: WindowHandle<BenchStage>, cx: &mut AsyncApp, report: &mut Report) {
    let gestures: u32 = std::env::var("TENTACLE_PLAYER_SEEKS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(40);
    let _ = handle.update(cx, |stage, _, cx| {
        stage.player.update(cx, |p, cx| p.load(request(), cx));
    });
    pause(cx, 5000).await;
    let inject = std::env::var("TENTACLE_PLAYER_SEEKS_INJECT").is_ok_and(|v| v == "1");
    let mut racing_ms: Vec<u32> = Vec::new();
    let mut rng = Lcg(7);
    let mut worst: f64 = 0.0;
    let mut visible = 0u32;
    for gesture in 0..gestures {
        // Un geste sur trois est une RAFALE (2 à 5 sauts à 60-250 ms) : des sauts empilés en vol.
        let burst = gesture % 3 == 0;
        let count = if burst { 2 + rng.next() % 4 } else { 1 };
        for _ in 0..count {
            skip(handle, cx, rng.delta());
            if burst {
                pause(cx, 60 + rng.next() % 190).await;
            }
        }
        if inject {
            // Attendre la reprise (fin du saut), puis ralentir le décodage.
            for _ in 0..60 {
                pause(cx, 50).await;
                if prop_text(handle, cx, "seeking").as_deref() == Some("no") {
                    break;
                }
            }
            // Un décodage À LA TRAÎNE pendant 1 s (filtre lourd), comme un décodeur ou une sortie
            // vidéo qui repart mal : l'image prend du retard sur le son, puis le filtre s'en va.
            command(handle, cx, &["vf", "add", "@lag:lavfi=[gblur=sigma=40:steps=6]"]);
            pause(cx, 1000).await;
            command(handle, cx, &["vf", "remove", "@lag"]);
        }
        // Après le saut : 2,5 s relevées toutes les 100 ms (la lecture repartie seulement).
        let mut visible_ms = 0u32;
        let drops0 = prop(handle, cx, "frame-drop-count").unwrap_or(0.0);
        let mut peak: f64 = 0.0;
        for _ in 0..25 {
            pause(cx, 100).await;
            let seeking = handle
                .update(cx, |s, _, cx| s.player.read(cx).mpv_property("seeking"))
                .ok()
                .flatten();
            if seeking.as_deref() == Some("yes") {
                continue;
            }
            if let Some(av) = prop(handle, cx, "avsync") {
                peak = peak.max(av.abs());
                visible_ms += if av.abs() > VISIBLE_AV_S { 100 } else { 0 };
            }
        }
        if inject {
            racing_ms.push(visible_ms);
        }
        let drops = prop(handle, cx, "frame-drop-count").unwrap_or(0.0) - drops0;
        let shown = peak > VISIBLE_AV_S || drops > 2.0;
        visible += u32::from(shown);
        worst = worst.max(peak);
        report.fact(
            &format!("geste {gesture:02}{}", if burst { " (rafale)" } else { "" }),
            format!(
                "|avsync| max {peak:.3} s, écart visible {visible_ms} ms, images perdues {drops:.0}{}",
                if shown { "  <<<" } else { "" }
            ),
        );
        pause(cx, 500 + rng.next() % 1500).await;
    }
    if inject {
        racing_ms.sort_unstable();
        let median = racing_ms.get(racing_ms.len() / 2).copied().unwrap_or(0);
        let worst_racing = racing_ms.last().copied().unwrap_or(0);
        report.fact(
            "retard injecté : écart resté visible",
            format!(
                "médiane {median} ms, pire {worst_racing} ms, sur {} sauts",
                racing_ms.len()
            ),
        );
        report.check(
            "la garde réaligne en moins de 500 ms (médiane)",
            median < 500,
            format!("médiane {median} ms"),
        );
        pause(cx, 300).await;
        return;
    }
    report.check(
        "aucun saut ne fait courir la vidéo après le son",
        visible == 0,
        format!("{visible} geste(s) sur {gestures} au-delà de {VISIBLE_AV_S} s ; pire |avsync| {worst:.3} s"),
    );
    pause(cx, 300).await;
}
