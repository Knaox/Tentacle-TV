//! Les petites mises en forme du tableau de bord des sessions (`format.ts`) :
//! minutage, débit, définition, codecs, position en direct.

const TICKS_PER_SECOND: f64 = 10_000_000.0;

/// `1:02:03` au-delà d'une heure, `2:03` en deçà.
pub fn format_clock(ticks: f64) -> String {
    let total = (ticks / TICKS_PER_SECOND).floor().max(0.0) as u64;
    let (hours, minutes, seconds) = (total / 3600, (total % 3600) / 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// « 8,5 Mb/s » (une décimale sous 10, aucune au-dessus), « 640 kb/s ».
pub fn format_bitrate(bits_per_second: Option<f64>, locale: &str) -> Option<String> {
    let bits = bits_per_second.filter(|b| *b > 0.0)?;
    let mbps = bits / 1_000_000.0;
    if mbps < 1.0 {
        return Some(format!("{} kb/s", (bits / 1000.0).round()));
    }
    let text = if mbps >= 10.0 {
        format!("{}", mbps.round())
    } else {
        format!("{:.1}", (mbps * 10.0).round() / 10.0)
    };
    let text = if locale.to_ascii_lowercase().starts_with("fr") {
        text.replace('.', ",")
    } else {
        text
    };
    Some(format!("{text} Mb/s"))
}

pub fn resolution_label(width: Option<f64>, height: Option<f64>) -> Option<String> {
    let (w, h) = (width.filter(|w| *w > 0.0)?, height.filter(|h| *h > 0.0)?);
    Some(
        match () {
            _ if w >= 3800.0 || h >= 2100.0 => "4K",
            _ if w >= 2500.0 || h >= 1400.0 => "1440p",
            _ if w >= 1900.0 || h >= 1000.0 => "1080p",
            _ if w >= 1200.0 || h >= 700.0 => "720p",
            _ => return Some(format!("{h}p")),
        }
        .to_owned(),
    )
}

pub fn codec_label(codec: Option<&str>) -> Option<String> {
    let codec = codec.filter(|c| !c.is_empty())?;
    let known = match codec.to_lowercase().as_str() {
        "h264" | "avc" => "H.264",
        "hevc" | "h265" => "HEVC",
        "av1" => "AV1",
        "vp9" => "VP9",
        "vp8" => "VP8",
        "mpeg2video" => "MPEG-2",
        "mpeg4" => "MPEG-4",
        "vc1" => "VC-1",
        "aac" => "AAC",
        "ac3" => "Dolby Digital",
        "eac3" => "Dolby Digital+",
        "truehd" => "TrueHD",
        "dts" => "DTS",
        "flac" => "FLAC",
        "opus" => "Opus",
        "mp3" => "MP3",
        "vorbis" => "Vorbis",
        "pcm_s16le" | "pcm_s24le" => "PCM",
        _ => return Some(codec.to_uppercase()),
    };
    Some(known.to_owned())
}

/// `SDR` ne mérite pas d'être dit ; le reste, si.
pub fn range_label(range: Option<&str>) -> Option<String> {
    let range = range.filter(|r| !r.is_empty() && *r != "SDR" && *r != "Unknown")?;
    Some(if range.starts_with("DOVI") {
        "Dolby Vision".to_owned()
    } else if range == "HDR10Plus" {
        "HDR10+".to_owned()
    } else {
        range.to_owned()
    })
}

pub fn channels_label(channels: Option<f64>) -> Option<String> {
    let channels = channels.filter(|c| *c > 0.0)?;
    Some(match channels as u32 {
        1 => "1.0".to_owned(),
        2 => "2.0".to_owned(),
        3 => "2.1".to_owned(),
        6 => "5.1".to_owned(),
        8 => "7.1".to_owned(),
        n => format!("{n} ch"),
    })
}

/// `None` : encodage logiciel (ou inconnu).
pub fn accelerator_label(kind: Option<&str>) -> Option<String> {
    let kind = kind.filter(|k| !k.is_empty() && !k.eq_ignore_ascii_case("none"))?;
    let known = match kind.to_lowercase().as_str() {
        "videotoolbox" => "VideoToolbox",
        "nvenc" => "NVENC",
        "qsv" => "Quick Sync",
        "vaapi" => "VA-API",
        "amf" => "AMF",
        "v4l2m2m" => "V4L2",
        "rkmpp" => "RKMPP",
        _ => return Some(kind.to_owned()),
    };
    Some(known.to_owned())
}

/// `VideoCodecNotSupported` → « Video codec not supported » (une raison sans traduction).
pub fn humanize_reason(reason: &str) -> String {
    let mut spaced = String::new();
    let mut previous_lower = false;
    for c in reason.chars() {
        if c.is_ascii_uppercase() && previous_lower {
            spaced.push(' ');
        }
        previous_lower = c.is_ascii_lowercase();
        spaced.push(c);
    }
    let words = spaced.to_lowercase();
    let mut chars = words.chars();
    chars
        .next()
        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
        .unwrap_or_default()
}

/// Les éléments présents, séparés de « · ».
pub fn join_parts<S: AsRef<str>>(parts: &[Option<S>]) -> String {
    parts
        .iter()
        .filter_map(|p| p.as_ref().map(AsRef::as_ref).filter(|p| !p.is_empty()))
        .collect::<Vec<_>>()
        .join(" · ")
}

/// La position à l'instant `now` (ms, notre horloge), extrapolée et bornée à la durée.
pub fn live_position_ticks(
    position_ticks: f64,
    position_at: f64,
    is_paused: bool,
    now: f64,
    clock_offset_ms: f64,
    run_time_ticks: Option<f64>,
) -> f64 {
    if is_paused {
        return position_ticks;
    }
    let elapsed = (now + clock_offset_ms - position_at).max(0.0);
    let ticks = position_ticks + elapsed * (TICKS_PER_SECOND / 1000.0);
    match run_time_ticks.filter(|r| *r > 0.0) {
        Some(run) => ticks.min(run),
        None => ticks,
    }
}
