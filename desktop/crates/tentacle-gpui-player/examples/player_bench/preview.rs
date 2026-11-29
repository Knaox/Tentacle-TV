//! L'épreuve « aperçu » : UN lecteur réutilisé, l'image DANS le cadre de la carte, d'une carte à
//! l'autre sans lag, le défilement suivi dans la même image, la pause, le rendu, le repos.
use gpui::{App, AsyncApp, WindowHandle};
use tentacle_gpui_player::preview::PreviewEvent;

use crate::preview_stage::{CARD, CARD_H, CARD_W, PAGE, PreviewBench};
use crate::report::{Report, footprint_mib, pause};

fn media(name: &str) -> String {
    let dir = std::env::var("TENTACLE_PLAYER_MEDIA").expect("TENTACLE_PLAYER_MEDIA : le dossier des médias");
    format!("{dir}/{name}.mkv")
}

pub fn start(handle: WindowHandle<PreviewBench>, cx: &mut App) {
    cx.spawn(async move |cx| {
        let mut report = Report::default();
        pause(cx, 600).await;
        run(handle, cx, &mut report).await;
        report.finish();
    })
    .detach();
}

fn on<R>(
    handle: WindowHandle<PreviewBench>,
    cx: &mut AsyncApp,
    f: impl FnOnce(&mut PreviewBench, &mut gpui::Window, &mut gpui::Context<PreviewBench>) -> R,
) -> R {
    handle.update(cx, f).expect("fenêtre fermée")
}

/// Combien de points d'épreuve du cadre de la carte `index` ne sont NI la carte NI la page (donc
/// de la vidéo), sur cinq ; et la couleur du coin (arrondi : la page doit y rester).
fn probe(handle: WindowHandle<PreviewBench>, cx: &mut AsyncApp, index: usize) -> (usize, [u8; 4]) {
    on(handle, cx, |bench, window, _| {
        let image = window.render_to_image().expect("rendu hors écran");
        let scale = window.scale_factor();
        let (x, y) = bench.card_origin(index);
        let at = |dx: f32, dy: f32| {
            let (px, py) = (((x + dx) * scale) as u32, ((y + dy) * scale) as u32);
            if px < image.width() && py < image.height() {
                image.get_pixel(px, py).0
            } else {
                [0, 0, 0, 0]
            }
        };
        let flat = |c: [u8; 4], rgb: u32| {
            let want = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8];
            (0..3).all(|i| c[i].abs_diff(want[i]) <= 2)
        };
        let points = [(0.5, 0.5), (0.25, 0.3), (0.75, 0.3), (0.25, 0.7), (0.75, 0.7)];
        let video = points
            .iter()
            .filter(|(fx, fy)| {
                let c = at(CARD_W * fx, CARD_H * fy);
                c[3] > 0 && !flat(c, CARD) && !flat(c, PAGE)
            })
            .count();
        (video, at(1.0, 1.0))
    })
}

async fn first_frame(
    handle: WindowHandle<PreviewBench>,
    cx: &mut AsyncApp,
    ticket: tentacle_gpui_player::preview::PreviewTicket,
) -> Option<f64> {
    for _ in 0..300 {
        pause(cx, 10).await;
        if let Some(at) = on(handle, cx, |b, _, _| b.first_frame_at(ticket)) {
            return Some(at);
        }
    }
    None
}

async fn run(handle: WindowHandle<PreviewBench>, cx: &mut AsyncApp, report: &mut Report) {
    let stats = |cx: &mut AsyncApp| on(handle, cx, |b, _, cx| b.player.read(cx).stats());
    let before = footprint_mib();

    // 1. Préchauffage : le cœur naît, rien ne joue, rien n'est peint.
    on(handle, cx, |b, _, cx| b.player.update(cx, |p, cx| p.warm(cx)));
    pause(cx, 400).await;
    let s = stats(cx);
    report.check(
        "préchauffé : un cœur, aucune image",
        s.cores_created == 1 && s.alive && s.painted == 0,
        format!("{s:?}"),
    );

    // 2. Carte A : la première image, puis la lecture DANS le cadre.
    let a = on(handle, cx, |b, w, cx| b.ask(0, media("sdr-bt709"), w, cx));
    let (video, _) = probe(handle, cx, 0);
    report.check(
        "avant la première image, rien n'est peint dans la carte",
        video == 0,
        format!("{video}/5 points de vidéo"),
    );
    let at = first_frame(handle, cx, a).await;
    report.check(
        "carte A : première image (lecteur chaud)",
        at.is_some_and(|ms| ms < 400.0),
        format!("{at:.0?} ms après la demande"),
    );
    let cpu = crate::report::cpu_seconds();
    pause(cx, 2000).await;
    report.fact(
        "processeur_en_apercu",
        format!(
            "{:.0} % d'un cœur (tout le processus : décodage, mise à l'échelle, GPUI)",
            (crate::report::cpu_seconds() - cpu) / 2.0 * 100.0
        ),
    );
    let s = stats(cx);
    report.check(
        "l'aperçu joue : mpv rend, l'interface reçoit, GPUI peint",
        s.rendered > 40 && s.received > 40 && s.painted > 40,
        format!("{s:?} en ~2 s"),
    );
    let (video, corner) = probe(handle, cx, 0);
    report.check(
        "l'image est DANS le cadre de la carte A",
        video >= 4,
        format!("{video}/5 points de vidéo"),
    );
    report.check(
        "coins arrondis : la page reste au coin du cadre",
        corner[..3] == [0x0d, 0x0b, 0x13],
        format!("{corner:?}"),
    );
    let button = on(handle, cx, |b, w, _| {
        let image = w.render_to_image().expect("rendu");
        let (x, y) = b.card_origin(0);
        let s = w.scale_factor();
        image
            .get_pixel(((x + CARD_W - 24.0) * s) as u32, ((y + 24.0) * s) as u32)
            .0
    });
    report.check(
        "un calque de la carte se peint PAR-DESSUS la vidéo",
        button[..3] == [0xff, 0x2d, 0x78],
        format!("{button:?}"),
    );

    // 3. De A à B : la source change, le lecteur reste ; jamais l'image de A dans B.
    let b_ticket = on(handle, cx, |b, w, cx| b.ask(1, media("hdr10-pq-4000nits"), w, cx));
    let (video_b, _) = probe(handle, cx, 1);
    report.check(
        "carte B, avant SA première image : rien (pas l'image de A)",
        video_b == 0,
        format!("{video_b}/5"),
    );
    let at = first_frame(handle, cx, b_ticket).await;
    report.check(
        "de A à B : première image de B",
        at.is_some_and(|ms| ms < 400.0),
        format!("{at:.0?} ms"),
    );
    pause(cx, 300).await;
    let (video_a, _) = probe(handle, cx, 0);
    let (video_b, _) = probe(handle, cx, 1);
    report.check(
        "B joue dans SON cadre, A n'est plus peinte",
        video_b >= 4 && video_a == 0,
        format!("B {video_b}/5, A {video_a}/5"),
    );
    let preempted = on(handle, cx, |bench, _, _| {
        bench
            .events
            .iter()
            .any(|(_, e)| *e == PreviewEvent::Preempted { ticket: a })
    });
    report.check("la carte A a appris qu'elle a perdu le lecteur", preempted, "Preempted");

    // 4. Rafale B → C → D (60 ms entre deux) : seule D s'installe, toujours le même cœur.
    let c_ticket = on(handle, cx, |b, w, cx| b.ask(2, media("sdr-bt709"), w, cx));
    pause(cx, 60).await;
    let d_ticket = on(handle, cx, |b, w, cx| b.ask(3, media("dv-p81-4000nits"), w, cx));
    let at = first_frame(handle, cx, d_ticket).await;
    report.check(
        "rafale C puis D : première image de D",
        at.is_some_and(|ms| ms < 400.0),
        format!("{at:.0?} ms"),
    );
    pause(cx, 300).await;
    let (video_c, _) = probe(handle, cx, 2);
    let (video_d, _) = probe(handle, cx, 3);
    let late_c = on(handle, cx, |bench, _, cx| bench.player.read(cx).is_showing(c_ticket));
    report.check(
        "seule D est peinte ; C ne montre rien après coup",
        video_d >= 4 && video_c == 0 && !late_c,
        format!("D {video_d}/5, C {video_c}/5"),
    );
    let s = stats(cx);
    report.check(
        "quatre cartes, UN seul cœur de mpv",
        s.cores_created == 1,
        format!("{s:?}"),
    );

    // 5. Le défilement : la rangée bouge, l'image suit dans la MÊME image dessinée.
    on(handle, cx, |b, _, cx| {
        b.offset = 300.0;
        cx.notify();
    });
    pause(cx, 120).await;
    let (video_d, corner) = probe(handle, cx, 3);
    report.check(
        "après défilement (300 pt), l'image est au nouveau cadre de D",
        video_d >= 4 && corner[..3] == [0x0d, 0x0b, 0x13],
        format!("{video_d}/5, coin {corner:?}"),
    );

    // 6. La pause est VRAIE : la position ne bouge plus ; elle repart.
    on(handle, cx, |b, _, cx| b.player.read(cx).set_paused(d_ticket, true));
    pause(cx, 400).await;
    let p1 = on(handle, cx, |b, _, cx| b.player.read(cx).position(d_ticket));
    pause(cx, 600).await;
    let p2 = on(handle, cx, |b, _, cx| b.player.read(cx).position(d_ticket));
    on(handle, cx, |b, _, cx| b.player.read(cx).set_paused(d_ticket, false));
    pause(cx, 600).await;
    let p3 = on(handle, cx, |b, _, cx| b.player.read(cx).position(d_ticket));
    report.check(
        "pause vraie, puis reprise",
        p1 == p2 && p3 > p2,
        format!("{p1:.2?} = {p2:.2?} puis {p3:.2?}"),
    );

    // 7. Rendre : plus rien n'est peint ; après le repos, le cœur part et la mémoire revient.
    let playing = footprint_mib();
    on(handle, cx, |b, _, cx| {
        b.player.update(cx, |p, cx| p.release(d_ticket, cx));
        b.active = None;
        cx.notify();
    });
    pause(cx, 300).await;
    let painted = stats(cx).painted;
    pause(cx, 500).await;
    let s = stats(cx);
    report.check(
        "rendu : plus aucune image peinte, le cœur reste chaud",
        s.painted == painted && s.alive,
        format!("{s:?}"),
    );
    pause(cx, 7500).await; // le repos (2,5 s au banc), puis un passage de la purge (4 s)
    let s = stats(cx);
    let after = footprint_mib();
    report.check("après le repos, le cœur est parti", !s.alive, format!("{s:?}"));
    report.fact(
        "empreinte_mib",
        format!("avant {before:?} ; en aperçu {playing:?} ; après le repos {after:?}"),
    );

    // 8. Un aperçu après le repos : un cœur neuf (à froid).
    let again = on(handle, cx, |b, w, cx| b.ask(0, media("sdr-bt709"), w, cx));
    let at = first_frame(handle, cx, again).await;
    let s = stats(cx);
    report.check(
        "après le repos : un cœur neuf, première image à froid",
        at.is_some() && s.cores_created == 2,
        format!("{at:.0?} ms ; {s:?}"),
    );
}
