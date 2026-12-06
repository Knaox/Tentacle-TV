//! Les essais du verdict « Lecture » et du badge (`verdict.rs`).
use super::*;

fn props(pairs: &[(&str, &str)]) -> Props {
    let mut props = Props::default();
    for (name, value) in pairs {
        props.insert(name, Some((*value).to_owned()));
    }
    props
}

fn line<'a>(section: &'a DebugSection, key: &str) -> &'a (String, String, Option<bool>) {
    section.lines.iter().find(|line| line.0 == key).expect("ligne présente")
}

const HDR10: &[(&str, &str)] = &[
    ("video-params/gamma", "pq"),
    ("video-params/primaries", "bt.2020"),
    ("video-params/sig-peak", "4.926108"),
    ("video-params/pixelformat", "yuv420p10"),
    ("video-params/w", "3840"),
    ("video-params/h", "2160"),
    ("video-codec", "hevc"),
    ("container-fps", "23.976"),
    ("hwdec-current", "vulkan"),
    ("demuxer-via-network", "no"),
];

#[test]
fn a_hdr_source_on_a_hdr_output_says_yes_with_the_target_peak() {
    let mut p = props(HDR10);
    p.insert("video-target-params/gamma", Some("pq".into()));
    p.insert("video-target-params/primaries", Some("bt.2020".into()));
    p.insert("video-target-params/max-luma", Some("1000".into()));
    let section = playback_section(&p, ScreenHdr::On);
    assert!(section.emphasis);
    assert_eq!(
        line(&section, "HDR"),
        &(
            "HDR".into(),
            "OUI — pq / bt.2020, crête 1000 cd/m², écran en HDR".into(),
            Some(true)
        )
    );
    assert_eq!(line(&section, "Source").1, "bt.2020 / pq, crête 1000 cd/m² · yuv420p10");
    assert_eq!(line(&section, "Image").1, "3840×2160 hevc · 23.976 i/s");
    assert_eq!(line(&section, "Décodage").1, "matériel — vulkan");
    assert_eq!(line(&section, "Origine").1, "disque — fichier local");
}

#[test]
fn a_hdr_source_brought_down_is_a_no_and_an_unsaid_output_is_unknown() {
    let mut mapped = props(HDR10);
    mapped.insert("video-target-params/gamma", Some("bt.1886".into()));
    let hdr = line(&playback_section(&mapped, ScreenHdr::On), "HDR").clone();
    assert_eq!(hdr.1, "NON — contenu pq ramené en SDR (bt.1886) : tone-mapping");
    assert_eq!(hdr.2, Some(false));
    // La sortie ne se dit pas : INCONNU, jamais un faux « non ».
    let unsaid = playback_section(&props(HDR10), ScreenHdr::On);
    assert_eq!(
        line(&unsaid, "HDR"),
        &(
            "HDR".into(),
            "INCONNU — contenu pq, la sortie ne se dit pas".into(),
            None
        )
    );
    assert!(line(&unsaid, "Sortie").1.starts_with("ne se dit pas"));
    // Sortie non dite vers un écran en SDR (X11 : l'API de rendu ne dit pas sa cible) : NON, sûr.
    let x11 = playback_section(&props(HDR10), ScreenHdr::Off);
    assert_eq!(
        line(&x11, "HDR"),
        &(
            "HDR".into(),
            "NON — contenu pq ramené en SDR : l'écran est en SDR".into(),
            Some(false)
        )
    );
}

#[test]
fn a_sdr_source_is_a_no_even_on_a_screen_left_in_hdr() {
    let p = props(&[
        ("video-params/gamma", "bt.1886"),
        ("video-target-params/gamma", "pq"),
        ("hwdec-current", "no"),
    ]);
    let section = playback_section(&p, ScreenHdr::On);
    assert_eq!(
        line(&section, "HDR"),
        &("HDR".into(), "NON — contenu SDR (bt.1886)".into(), None)
    );
    assert_eq!(line(&section, "Décodage").2, Some(false));
    assert_eq!(
        playback_section(&Props::default(), ScreenHdr::Unknown).lines[0].1,
        "INCONNU — pas encore d'image"
    );
}

#[test]
fn dropped_or_late_frames_turn_the_cadence_bad_and_a_transcode_is_said() {
    let p = props(&[
        ("frame-drop-count", "2"),
        ("vo-delayed-frame-count", "1"),
        ("estimated-vf-fps", "23.976"),
        ("display-fps", "60"),
        ("path", "http://serveur/videos/abc/master.m3u8?api_key=secret"),
        ("demuxer-via-network", "yes"),
    ]);
    let section = playback_section(&p, ScreenHdr::Unknown);
    assert_eq!(
        line(&section, "Cadence"),
        &(
            "Cadence".into(),
            "rendu 23.98 · écran 60 — 2 perdue(s), 1 en retard".into(),
            Some(false)
        )
    );
    assert!(line(&section, "Origine").1.contains("TRANSCODÉ"));
    // Le chemin (il porte un jeton) n'est écrit dans AUCUNE ligne.
    assert!(section.lines.iter().all(|line| !line.1.contains("secret")));
}

#[test]
fn a_hdr_signal_to_a_sdr_screen_is_a_no_and_an_unread_screen_is_said() {
    let mut p = props(HDR10);
    p.insert("video-target-params/gamma", Some("pq".into()));
    p.insert("video-target-params/primaries", Some("bt.2020".into()));
    p.insert("video-target-params/max-luma", Some("1000".into()));
    // Wayland, écran resté en SDR : le compositeur ramène le PQ en SDR — pas de HDR à l'écran.
    let off = line(&playback_section(&p, ScreenHdr::Off), "HDR").clone();
    assert!(off.1.starts_with("NON — pq transmis, mais l'écran est en SDR"));
    assert_eq!(off.2, Some(false));
    // L'écran ne se lit pas (un autre bureau) : le OUI du couple, dit comme tel, sans le vert.
    let unread = line(&playback_section(&p, ScreenHdr::Unknown), "HDR").clone();
    assert!(
        unread
            .1
            .starts_with("OUI côté lecteur — pq / bt.2020, crête 1000 cd/m²")
    );
    assert_eq!(unread.2, None);
}

#[test]
fn the_source_says_its_real_format_and_hides_an_unsaid_peak() {
    let p = props(&[
        ("video-params/gamma", "bt.1886"),
        ("video-params/primaries", "bt.709"),
        ("video-params/sig-peak", "0.000000"),
        ("video-params/pixelformat", "vulkan"),
        ("video-params/hw-pixelformat", "nv12"),
        ("video-format", "h264"),
        ("video-codec", "H.264 / AVC / MPEG-4 AVC / MPEG-4 part 10"),
        ("video-params/w", "1920"),
        ("video-params/h", "1080"),
    ]);
    let section = playback_section(&p, ScreenHdr::Unknown);
    assert_eq!(line(&section, "Source").1, "bt.709 / bt.1886 · nv12");
    assert_eq!(line(&section, "Image").1, "1920×1080 h264");
}

#[test]
fn the_badge_reads_the_pair_and_the_screen_and_says_sdr_too() {
    let label = |source, target, screen| badge(source, target, screen).map(|badge| (badge.label, badge.tone));
    let on = ScreenHdr::On;
    assert_eq!(label(Some("pq"), Some("pq"), on), Some(("HDR".into(), BadgeTone::Good)));
    assert_eq!(
        label(Some("bt.1886"), Some("pq"), on),
        Some(("SDR".into(), BadgeTone::Plain))
    );
    assert_eq!(
        label(Some("pq"), Some("bt.1886"), on),
        Some(("HDR → SDR".into(), BadgeTone::Warn))
    );
    assert_eq!(label(Some("hlg"), None, on), Some(("HDR ?".into(), BadgeTone::Unknown)));
    // X11 : la sortie ne se dit pas, l'écran est en SDR — ramené en SDR, jamais « HDR ? ».
    assert_eq!(
        label(Some("pq"), None, ScreenHdr::Off),
        Some(("HDR → SDR".into(), BadgeTone::Warn))
    );
    assert_eq!(label(None, None, on), None);
    // Du PQ vers un écran en SDR : ramené en SDR par le système. Écran non lu : « HDR », sans le vert.
    assert_eq!(
        label(Some("pq"), Some("pq"), ScreenHdr::Off),
        Some(("HDR → SDR".into(), BadgeTone::Warn))
    );
    assert_eq!(
        label(Some("pq"), Some("pq"), ScreenHdr::Unknown),
        Some(("HDR".into(), BadgeTone::Unknown))
    );
    assert_eq!(
        badge(Some("pq"), Some("pq"), ScreenHdr::Off).map(|badge| badge.detail),
        Some("source pq → sortie pq, écran en SDR".into())
    );
    assert_eq!(
        badge(Some("pq"), None, ScreenHdr::Unknown).map(|badge| badge.detail),
        Some("source pq → sortie non dite".into())
    );
}
